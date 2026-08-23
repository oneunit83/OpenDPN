use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use anyhow::Result;
use uuid::Uuid;

pub async fn fetch_server_list(url: &str) -> Result<ServerList> {
    let client = reqwest::Client::new();
    let resp = client.get(url).send().await?;
    let list: ServerList = resp.json().await?;
    Ok(list)
}
pub struct SignalingClient {
    pub session_id: String,
    expected_server_id: Option<String>,
    ws_tx: mpsc::UnboundedSender<Message>,
    incoming_tx: mpsc::UnboundedSender<SignalMessage>,
    pub incoming_rx: Arc<Mutex<mpsc::UnboundedReceiver<SignalMessage>>>,
}
pub async fn connect(server_url: &str, expected_server_id: Option<String>) -> Result<Arc<Self>> {
    // ... подключение ...
    let session_id = Uuid::new_v4().to_string();
    // ...
    // После установки соединения ожидаем server_hello
    // Можно обработать в фоновой задаче приёма сообщений.
    // Проще: после spawn задач, до возврата Self, выполнить проверку.
    // Но так как connect асинхронный, можно внутри приемной задачи.
    // В упрощённом варианте: клиент не проверяет сразу, а полагается на дальнейшую логику.
    // Реализуем проверку в receive(), фильтруя server_hello.
    Ok(Arc::new(Self {
        session_id,
        expected_server_id,
        ws_tx,
        incoming_tx,
        incoming_rx: Arc::new(Mutex::new(incoming_rx)),
    }))
}
// Внутри tokio::spawn, при получении text:
if let Ok(signal) = serde_json::from_str::<SignalMessage>(&text) {
    if signal.msg_type == "server_hello" {
        if let Some(payload) = &signal.payload {
            if let (Some(server_id), Some(public_key), Some(signature)) = (
                payload.get("server_id").and_then(|v| v.as_str()),
                payload.get("public_key").and_then(|v| v.as_str()),
                payload.get("signature").and_then(|v| v.as_str()),
            ) {
                // Проверка соответствия ожидаемому
                if let Some(expected) = &expected_server_id {
                    if expected != server_id {
                        // Разорвать соединение: можно просто прекратить приём
                        // Но у нас нет ссылки на ws_sender, поэтому просто игнорируем
                        log::error!("Server ID mismatch");
                        break;
                    }
                }
                // Проверка подписи (если нужно)
                if let (Ok(pub_key_bytes), Ok(sig_bytes)) = (
                    hex::decode(public_key),
                    hex::decode(signature),
                ) {
                    if pub_key_bytes.len() == 32 && sig_bytes.len() == 64 {
                        if let Ok(public_key) = ed25519_dalek::PublicKey::from_bytes(&pub_key_bytes) {
                            if let Ok(signature) = ed25519_dalek::Signature::from_bytes(&sig_bytes) {
                                use ed25519_dalek::Verifier;
                                if public_key.verify(server_id.as_bytes(), &signature).is_err() {
                                    log::error!("Invalid server signature");
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // Остальные сообщения передаем в канал
    let _ = incoming_tx_clone.send(signal);
}

#[no_mangle]
pub extern "C" fn signaling_connect(
    server_url: *const c_char,
    expected_server_id: *const c_char,
) -> *mut c_char {
    let server = unsafe { CStr::from_ptr(server_url) }.to_str().unwrap().to_string();
    let expected = if expected_server_id.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(expected_server_id) }.to_str().unwrap().to_string())
    };
    let result = RUNTIME.block_on(async {
        let client = SignalingClient::connect(&server, expected).await?;
        *SIGNALING_CLIENT.lock().await = Some(client);
        Ok(())
    });
    match result {
        Ok(_) => c_string("{\"status\":\"signaling_connected\"}"),
        Err(e) => c_string(&format!("{{\"error\":\"{}\"}}", e)),
    }
}



#[derive(Debug, Clone)]
pub struct SignalMessage {
    pub msg_type: String,
    pub from: String,
    pub payload: Option<Value>,
}

pub struct SignalingClient {
    pub session_id: String,  // временный идентификатор
    ws_tx: mpsc::UnboundedSender<Message>,
    incoming_tx: mpsc::UnboundedSender<SignalMessage>,
    pub incoming_rx: Arc<Mutex<mpsc::UnboundedReceiver<SignalMessage>>>,
}

impl SignalingClient {
    pub async fn connect(server_url: &str) -> Result<Arc<Self>> {
        let url = url::Url::parse(server_url)?;
        let (ws_stream, _) = connect_async(url).await?;
        let (mut ws_sender, mut ws_receiver) = ws_stream.split();

        // Генерируем случайный session_id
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
                if ws_sender.send(msg).await.is_err() { break; }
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
            "from": self.session_id,   // используем временный ID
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
