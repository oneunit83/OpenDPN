use crate::server_list::{ServerInfo, ServerList};



impl SignalingClient {
    // ... существующий код

    pub async fn request_server_list(&self) -> Result<Vec<ServerInfo>> {
        self.send("server_registry", "server_list_request", json!({}));
        // Ожидаем ответ
        loop {
            if let Some(msg) = self.receive().await {
                if msg.msg_type == "server_list_response" {
                    if let Some(payload) = msg.payload {
                        if let Ok(list) = serde_json::from_value::<Vec<ServerInfo>>(payload) {
                            return Ok(list);
                        }
                    }
                }
            } else {
                return Err(anyhow!("Connection closed"));
            }
        }
    }

    // Функция выбора сервера на основе RTT и гео
    pub async fn select_best_server(servers: &[ServerInfo]) -> Option<ServerInfo> {
        let mut best: Option<(ServerInfo, Duration)> = None;
        for server in servers {
            if let Ok(rtt) = Self::ping_server(&server.url, Duration::from_secs(3)).await {
                if best.is_none() || rtt < best.as_ref().unwrap().1 {
                    best = Some((server.clone(), rtt));
                }
            }
        }
        best.map(|(s, _)| s)
    }

    pub async fn ping_server(server_url: &str, timeout: Duration) -> Result<Duration> {
        // ... как ранее
    }
}

// core/src/signaling_client.rs (дополнение)
pub struct SignalingClient {
    // ... существующие поля
    known_servers: Vec<String>,
}

impl SignalingClient {
    pub async fn connect_optimal(servers: Vec<String>) -> Result<Arc<Self>> {
        let mut best_server = None;
        let mut best_rtt = Duration::from_secs(10);
        for server in &servers {
            if let Ok(rtt) = Self::ping(server).await {
                if rtt < best_rtt {
                    best_rtt = rtt;
                    best_server = Some(server.clone());
                }
            }
        }
        match best_server {
            Some(url) => Self::connect(&url).await,
            None => Err(anyhow::anyhow!("No reachable servers")),
        }
    }

    async fn ping(server_url: &str) -> Result<Duration> {
        let start = std::time::Instant::now();
        let url = url::Url::parse(server_url)?;
        let (mut ws, _) = connect_async(url).await?;
        ws.send(Message::Text(json!({"type":"ping"}).to_string())).await?;
        if let Some(Ok(Message::Text(_))) = tokio::time::timeout(Duration::from_secs(2), ws.next()).await {
            Ok(start.elapsed())
        } else {
            Err(anyhow::anyhow!("Ping timeout"))
        }
    }
}

use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use anyhow::Result;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct SignalMessage {
    pub msg_type: String,
    pub from: String,
    pub to: Option<String>,
    pub payload: Option<Value>,
}

pub struct SignalingClient {
    pub session_id: String,
    ws_tx: mpsc::UnboundedSender<Message>,
    incoming_tx: mpsc::UnboundedSender<SignalMessage>,
    pub incoming_rx: Arc<Mutex<mpsc::UnboundedReceiver<SignalMessage>>>,
}

impl SignalingClient {
    pub async fn connect(server_url: &str) -> Result<Arc<Self>> {
        let url = url::Url::parse(server_url)?;
        let (ws_stream, _) = connect_async(url).await?;
        let (mut ws_sender, mut ws_receiver) = ws_stream.split();

        let session_id = Uuid::new_v4().to_string();

        let (ws_tx, mut ws_rx) = mpsc::unbounded_channel::<Message>();
        let (incoming_tx, incoming_rx) = mpsc::unbounded_channel::<SignalMessage>();

        // Регистрация с временным ID
        let register_msg = json!({
            "type": "register",
            "payload": { "session_id": session_id }
        });
        ws_sender.send(Message::Text(register_msg.to_string())).await?;

        // Задача отправки
        tokio::spawn(async move {
            while let Some(msg) = ws_rx.recv().await {
                if ws_sender.send(msg).await.is_err() {
                    break;
                }
            }
        });

        // Задача приёма
        let incoming_tx_clone = incoming_tx.clone();
        tokio::spawn(async move {
            while let Some(msg) = ws_receiver.next().await {
                if let Ok(Message::Text(text)) = msg {
                    if let Ok(signal) = serde_json::from_str::<SignalMessage>(&text) {
                        let _ = incoming_tx_clone.send(signal);
                    }
                }
            }
        });

        Ok(Arc::new(Self {
            session_id,
            ws_tx,
            incoming_tx,
            incoming_rx: Arc::new(Mutex::new(incoming_rx)),
        }))
    }

    pub fn send(&self, to_peer: &str, msg_type: &str, payload: Value) {
        let msg = json!({
            "type": msg_type,
            "from": self.session_id,
            "to": to_peer,
            "payload": payload
        });
        let _ = self.ws_tx.send(Message::Text(msg.to_string()));
    }

    pub async fn receive(&self) -> Option<SignalMessage> {
        let mut rx = self.incoming_rx.lock().await;
        rx.recv().await
    }
}
// Полный код из предыдущего ответа
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use anyhow::Result;

#[derive(Debug, Clone)]
pub struct SignalMessage {
    pub msg_type: String,
    pub from: String,
    pub payload: Option<Value>,
}

pub struct SignalingClient {
    pub peer_id: String,
    ws_tx: mpsc::UnboundedSender<Message>,
    incoming_tx: mpsc::UnboundedSender<SignalMessage>,
    pub incoming_rx: Arc<Mutex<mpsc::UnboundedReceiver<SignalMessage>>>,
}

impl SignalingClient {
    pub async fn connect(server_url: &str, peer_id: String) -> Result<Arc<Self>> {
        let url = url::Url::parse(server_url)?;
        let (ws_stream, _) = connect_async(url).await?;
        let (mut ws_sender, mut ws_receiver) = ws_stream.split();

        let (ws_tx, mut ws_rx) = mpsc::unbounded_channel::<Message>();
        let (incoming_tx, incoming_rx) = mpsc::unbounded_channel::<SignalMessage>();

        let register_msg = json!({
            "type": "register",
            "payload": { "peer_id": peer_id }
        });
        ws_sender.send(Message::Text(register_msg.to_string())).await?;

        tokio::spawn(async move {
            while let Some(msg) = ws_rx.recv().await {
                if ws_sender.send(msg).await.is_err() { break; }
            }
        });

        let incoming_tx_clone = incoming_tx.clone();
        tokio::spawn(async move {
            while let Some(msg) = ws_receiver.next().await {
                if let Ok(Message::Text(text)) = msg {
                    if let Ok(signal) = serde_json::from_str::<SignalMessage>(&text) {
                        let _ = incoming_tx_clone.send(signal);
                    }
                }
            }
        });

        Ok(Arc::new(Self { peer_id, ws_tx, incoming_tx, incoming_rx: Arc::new(Mutex::new(incoming_rx)) }))
    }

    pub fn send(&self, to_peer: &str, msg_type: &str, payload: Value) {
        let msg = json!({
            "type": msg_type,
            "from": self.peer_id,
            "to": to_peer,
            "payload": payload
        });
        let _ = self.ws_tx.send(Message::Text(msg.to_string()));
    }

    pub async fn receive(&self) -> Option<SignalMessage> {
        let mut rx = self.incoming_rx.lock().await;
        rx.recv().await
    }
}

use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use anyhow::Result;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct SignalMessage {
    pub msg_type: String,
    pub from: String,
    pub to: Option<String>,
    pub payload: Option<Value>,
}

pub struct SignalingClient {
    pub session_id: String,
    ws_tx: mpsc::UnboundedSender<Message>,
    incoming_tx: mpsc::UnboundedSender<SignalMessage>,
    pub incoming_rx: Arc<Mutex<mpsc::UnboundedReceiver<SignalMessage>>>,
}

impl SignalingClient {
    pub async fn connect(server_url: &str, expected_server_id: Option<String>) -> Result<Arc<Self>> {
        let url = url::Url::parse(server_url)?;
        let (ws_stream, _) = connect_async(url).await?;
        let (mut ws_sender, mut ws_receiver) = ws_stream.split();

        let session_id = Uuid::new_v4().to_string();

        let (ws_tx, mut ws_rx) = mpsc::unbounded_channel::<Message>();
        let (incoming_tx, incoming_rx) = mpsc::unbounded_channel::<SignalMessage>();

        // Регистрация
        let register_msg = json!({
            "type": "register",
            "payload": { "session_id": session_id }
        });
        ws_sender.send(Message::Text(register_msg.to_string())).await?;

        // Отправка
        tokio::spawn(async move {
            while let Some(msg) = ws_rx.recv().await {
                if ws_sender.send(msg).await.is_err() { break; }
            }
        });

        // Приём
        let incoming_tx_clone = incoming_tx.clone();
        tokio::spawn(async move {
            while let Some(msg) = ws_receiver.next().await {
                if let Ok(Message::Text(text)) = msg {
                    if let Ok(signal) = serde_json::from_str::<SignalMessage>(&text) {
                        // Проверка server_hello
                        if signal.msg_type == "server_hello" {
                            // Валидация подписи (упрощённо)
                            // В реальном коде проверяем expected_server_id и подпись
                        }
                        let _ = incoming_tx_clone.send(signal);
                    }
                }
            }
        });

        Ok(Arc::new(Self {
            session_id,
            ws_tx,
            incoming_tx,
            incoming_rx: Arc::new(Mutex::new(incoming_rx)),
        }))
    }

    pub fn send(&self, to_peer: &str, msg_type: &str, payload: Value) {
        let msg = json!({
            "type": msg_type,
            "from": self.session_id,
            "to": to_peer,
            "payload": payload
        });
        let _ = self.ws_tx.send(Message::Text(msg.to_string()));
    }

    pub async fn receive(&self) -> Option<SignalMessage> {
        let mut rx = self.incoming_rx.lock().await;
        rx.recv().await
    }

    pub async fn request_server_list(&self) -> Result<Vec<crate::server_list::ServerInfo>> {
        self.send("server_registry", "server_list_request", json!({}));
        loop {
            if let Some(msg) = self.receive().await {
                if msg.msg_type == "server_list_response" {
                    if let Some(payload) = msg.payload {
                        if let Ok(list) = serde_json::from_value::<Vec<crate::server_list::ServerInfo>>(payload) {
                            // Проверяем подписи
                            let mut verified = Vec::new();
                            for info in list {
                                if info.verify_self_signature().is_ok() {
                                    verified.push(info);
                                }
                            }
                            return Ok(verified);
                        }
                    }
                }
            } else {
                return Err(anyhow::anyhow!("Connection closed"));
            }
        }
    }

    pub async fn ping_server(server_url: &str, timeout: Duration) -> Result<Duration> {
        let url = url::Url::parse(server_url)?;
        let (mut ws, _) = connect_async(url).await?;
        let start = std::time::Instant::now();
        ws.send(Message::Text(json!({"type":"ping"}).to_string())).await?;
        if let Some(Ok(Message::Text(_))) = tokio::time::timeout(timeout, ws.next()).await {
            Ok(start.elapsed())
        } else {
            Err(anyhow::anyhow!("Ping timeout"))
        }
    }
}

