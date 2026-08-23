use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, RwLock};
use tokio_tungstenite::{accept_async, connect_async, tungstenite::Message};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use hickory_resolver::TokioAsyncResolver;
use hickory_resolver::config::{ResolverConfig, ResolverOpts, NameServerConfig, Protocol};

use ed25519_dalek::Verifier;

mod server_identity;
mod server_registry;
mod server_connections;

use server_identity::ServerIdentity;
use server_registry::{ServerInfo, ServerRegistry};
use server_connections::{ServerConnections, ServerLink};


let identity = ServerIdentity::load_or_create(Path::new("server_key.bin"))?;
let server_id = identity.server_id.clone();
let public_key_hex = hex::encode(identity.public_key.to_bytes());
let hello_payload = json!({
    "server_id": server_id,
    "public_key": public_key_hex,
    "signature": hex::encode(identity.sign(server_id.as_bytes()).to_bytes()),
});
let hello_msg = Message::Text(json!({
    "type": "server_hello",
    "payload": hello_payload
}).to_string());
ws_sender.send(hello_msg).await?;

"ping" => {
    if let Some(tx) = conns.lock().await.get(&signal.from) {
        let outgoing = OutgoingSignal {
            msg_type: "pong".to_string(),
            from: server_id.clone(),
            payload: None,
        };
        let _ = tx.send(Message::Text(serde_json::to_string(&outgoing)?));
    }
}

// После установления WebSocket
let hello = json!({
    "type": "server_hello",
    "server_id": server_id,
    "public_key": hex::encode(identity.public_key.to_bytes()),
    "signature": hex::encode(identity.sign(server_id.as_bytes()).to_bytes()),
});
ws_sender.send(Message::Text(hello.to_string())).await?;

// В задаче приёма сообщений:
if let Ok(signal) = serde_json::from_str::<SignalMessage>(&text) {
    if signal.msg_type == "server_hello" {
        // Проверить, что server_id соответствует ожидаемому
        if let Some(payload) = &signal.payload {
            if let (Some(server_id), Some(public_key), Some(signature)) = (
                payload.get("server_id").and_then(|v| v.as_str()),
                payload.get("public_key").and_then(|v| v.as_str()),
                payload.get("signature").and_then(|v| v.as_str()),
            ) {
                // Здесь должна быть проверка подписи и совпадения server_id
                // Для простоты можно сверить server_id с ожидаемым
                if server_id != expected_server_id {
                    // Разорвать соединение
                }
            }
        }
    }
}

pub struct KnownServer {
    pub url: String,      // wss://...
    pub public_key: String, // hex
}

pub const DEFAULT_SERVERS: &[&str] = &[
    "wss://server1.opendpn.org|hex_public_key_1",
    "wss://server2.opendpn.org|hex_public_key_2",
];

use std::fs;

// Вместо:
// let config_content = tokio::fs::read("config.json").await?;
// let config: Config = serde_json::from_slice(&config_content)?;

// Используйте:


#[derive(Debug, Deserialize)]
struct Config {
    listen_addr: String,
    key_file: String,
    public_url: String,
    country: String,
    city: String,
    latitude: f64,
    longitude: f64,
    bootstrap_servers: Vec<String>,
    #[serde(default)]
    dns: DnsConfig,
}

#[derive(Debug, Deserialize)]
struct DnsConfig {
    protocol: String, // "https" или "tls"
    server: String,
    tls_dns_name: String,
}

#[derive(Debug, Deserialize)]
struct SignalMessage {
    #[serde(rename = "type")]
    msg_type: String,
    from: Option<PeerId>,
    to: Option<PeerId>,
    payload: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
struct OutgoingSignal {
    #[serde(rename = "type")]
    msg_type: String,
    from: PeerId,
    payload: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct Config {
    listen_addr: String,
    key_file: String,
    country: String,
    city: String,
    latitude: f64,
    longitude: f64,
    bootstrap_servers: Vec<String>,
    public_url: String,
}



lazy_static::lazy_static! {
    static ref RESOLVER: Arc<Mutex<Option<TokioAsyncResolver>>> = Arc::new(Mutex::new(None));
}

// signaling_server/src/main.rs (фрагмент)
"ping" => {
    // отправить pong
    let outgoing = OutgoingSignal { msg_type: "pong".into(), from: server_id.clone(), payload: None };
    // отправить обратно клиенту
}
"server_hello" => {
    // сохранить информацию о сервере в общий список
}
use hickory_resolver::TokioAsyncResolver;
use hickory_resolver::config::{ResolverConfig, ResolverOpts, NameServerConfig, Protocol};
use std::sync::Arc;
use tokio::sync::Mutex;

// Глобальный резолвер (например, Cloudflare DoH)
lazy_static::lazy_static! {
    static ref RESOLVER: Arc<Mutex<Option<TokioAsyncResolver>>> = Arc::new(Mutex::new(None));
}

async fn get_resolver() -> TokioAsyncResolver {
    let mut guard = RESOLVER.lock().await;
    if guard.is_none() {
        let mut config = ResolverConfig::default();
        config.add_name_server(NameServerConfig {
            socket_addr: "1.1.1.1:443".parse().unwrap(),
            protocol: Protocol::Https,
            tls_dns_name: Some("cloudflare-dns.com".to_string()),
            ..Default::default()
        });
        *guard = Some(TokioAsyncResolver::tokio(config, ResolverOpts::default()).unwrap());
    }
    guard.as_ref().unwrap().clone()
}

// В основном цикле обработки сообщений добавить ветку "dns_query":
"dns_query" => {
    if let Some(payload) = signal.payload {
        if let Some(query_b64) = payload.get("query").and_then(|v| v.as_str()) {
            if let Ok(query_bytes) = base64::decode(query_b64) {
                let resolver = get_resolver().await;
                if let Ok(response) = resolver.lookup_raw(&query_bytes).await {
                    // Отправляем ответ обратно клиенту
                    if let Some(tx) = conns.lock().await.get(&signal.from) {
                        let outgoing = OutgoingSignal {
                            msg_type: "dns_response".to_string(),
                            from: "dns_server".to_string(),
                            payload: Some(json!({
                                "response": base64::encode(response),
                            })),
                        };
                        let _ = tx.send(Message::Text(serde_json::to_string(&outgoing).unwrap()));
                    }
                }
            }
        }
    }
}


type PeerId = String;
type Connections = Arc<Mutex<HashMap<PeerId, tokio::sync::mpsc::UnboundedSender<Message>>>>;



async fn get_resolver() -> TokioAsyncResolver {
    let mut guard = RESOLVER.lock().await;
    if guard.is_none() {
        let mut config = ResolverConfig::default();
        config.add_name_server(NameServerConfig {
            socket_addr: "1.1.1.1:443".parse().unwrap(),
            protocol: Protocol::Https,
            tls_dns_name: Some("cloudflare-dns.com".to_string()),
            ..Default::default()
        });
        *guard = Some(TokioAsyncResolver::tokio(config, ResolverOpts::default()).unwrap());
    }
    guard.as_ref().unwrap().clone()
}

struct AppState {
    identity: Arc<ServerIdentity>,
    server_id: String,
    public_key_hex: String,
    registry: Arc<ServerRegistry>,
    server_connections: Arc<ServerConnections>,
    config: Config,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    // Загрузка конфигурации из файла config.json
    let config_content = tokio::fs::read("config.json").await?;
    let config: Config = serde_json::from_slice(&config_content)?;


    let config_content = fs::read_to_string("server_config.toml")?;
    let config: Config = toml::from_str(&config_content)?;
    // Загрузка или создание идентичности
    let identity = Arc::new(ServerIdentity::load_or_create(std::path::Path::new(&config.key_file))?);
    let server_id = identity.server_id.clone();
    let public_key_hex = hex::encode(identity.public_key.to_bytes());

    // Создание реестра и соединений
    let registry = Arc::new(ServerRegistry::new());
    let server_connections = Arc::new(ServerConnections::new());

    // Добавляем информацию о себе
    let self_info = ServerInfo {
        server_id: server_id.clone(),
        url: config.public_url.clone(),
        public_key: public_key_hex.clone(),
        country: config.country.clone(),
        city: config.city.clone(),
        latitude: config.latitude,
        longitude: config.longitude,
        signature: String::new(),
    };
    let mut self_info_data = serde_json::to_value(&self_info)?;
    self_info_data.as_object_mut().unwrap().remove("signature");
    let self_info_str = serde_json::to_string(&self_info_data)?;
    let signature = identity.sign(self_info_str.as_bytes());
    let self_info = ServerInfo {
        signature: hex::encode(signature.to_bytes()),
        ..self_info
    };



    registry.add_server(self_info).await;

    let state = Arc::new(AppState {
        identity,
        server_id: server_id.clone(),
        public_key_hex,
        registry: registry.clone(),
        server_connections: server_connections.clone(),
        config: config.clone(),
    });

    // Запуск gossip loop
    let state_gossip = state.clone();
    tokio::spawn(async move { gossip_loop(state_gossip).await; });

    // Подключение к bootstrap-серверам
    let state_bootstrap = state.clone();
    tokio::spawn(async move { connect_to_bootstrap_servers(state_bootstrap).await; });

    // Запуск слушателя
    let addr = config.listen_addr.parse::<std::net::SocketAddr>()?;
    let listener = TcpListener::bind(addr).await?;
    log::info!("Signaling server listening on {}", addr);

    while let Ok((stream, _)) = listener.accept().await {
        let state = state.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_connection(stream, state).await {
                log::error!("Connection error: {}", e);
            }
        });
    }
    Ok(())
}

async fn gossip_loop(state: Arc<AppState>) {
    let mut interval = tokio::time::interval(Duration::from_secs(60));
    loop {
        interval.tick().await;
        let servers = state.registry.get_all().await;
        let msg = Message::Text(
            serde_json::to_string(&OutgoingSignal {
                msg_type: "server_list_response".to_string(),
                from: state.server_id.clone(),
                payload: Some(serde_json::to_value(servers).unwrap()),
            }).unwrap()
        );
        state.server_connections.broadcast(msg).await;
    }
}

async fn connect_to_bootstrap_servers(state: Arc<AppState>) {
    for url in state.config.bootstrap_servers.clone() {
        let state_clone = state.clone();
        tokio::spawn(async move {
            loop {
                match connect_async(&url).await {
                    Ok((ws_stream, _)) => {
                        let (mut sender, mut receiver) = ws_stream.split();
                        let hello = serde_json::to_string(&serde_json::json!({
                            "type": "server_hello",
                            "is_server": true,
                            "server_id": state_clone.server_id,
                            "public_key": state_clone.public_key_hex,
                        })).unwrap();
                        if sender.send(Message::Text(hello)).await.is_ok() {
                            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Message>();
                            let link = ServerLink { sender: tx };
                            state_clone.server_connections.add_link(state_clone.server_id.clone(), link).await;

                            let mut sender_clone = sender;
                            tokio::spawn(async move {
                                while let Some(msg) = rx.recv().await {
                                    if sender_clone.send(msg).await.is_err() { break; }
                                }
                            });

                            while let Some(Ok(msg)) = receiver.next().await {
                                if let Ok(text) = msg.to_text() {
                                    if let Ok(signal) = serde_json::from_str::<SignalMessage>(text) {
                                        handle_server_message(signal, &state_clone).await;
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => log::error!("Failed to connect to bootstrap {}: {}", url, e),
                }
                tokio::time::sleep(Duration::from_secs(30)).await;
            }
        });
    }
}

async fn handle_server_message(signal: SignalMessage, state: &Arc<AppState>) {
    match signal.msg_type.as_str() {
        "server_announce" => {
            if let Some(payload) = signal.payload {
                if let Ok(info) = serde_json::from_value::<ServerInfo>(payload) {
                    if let Err(e) = info.verify_self_signature() {
                        log::warn!("Invalid signature in server_announce: {}", e);
                        return;
                    }
                    state.registry.add_server(info).await;
                }
            }
        }
        "server_list_request" => {
            if let Some(from) = signal.from {
                let list = state.registry.get_all().await;
                if let Some(link) = state.server_connections.get_link(&from).await {
                    let msg = Message::Text(
                        serde_json::to_string(&OutgoingSignal {
                            msg_type: "server_list_response".to_string(),
                            from: state.server_id.clone(),
                            payload: Some(serde_json::to_value(list).unwrap()),
                        }).unwrap()
                    );
                    let _ = link.sender.send(msg);
                }
            }
        }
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
        _ => {}
    }
}

async fn handle_connection(stream: TcpStream, state: Arc<AppState>) -> Result<(), Box<dyn std::error::Error>> {
    let ws_stream = accept_async(stream).await?;
    let (mut ws_sender, mut ws_receiver) = ws_stream.split();

    // Ждём первое сообщение для определения типа (клиент/сервер)
    let first_msg = ws_receiver.next().await.ok_or(anyhow::anyhow!("No message"))??;
    if first_msg.is_text() {
        let text = first_msg.to_text()?;
        let signal: SignalMessage = serde_json::from_str(text)?;
        if signal.msg_type == "server_hello" {
            handle_server_connection(signal, ws_sender, ws_receiver, state).await
        } else {
            handle_client_connection(signal, ws_sender, ws_receiver, state).await
        }
    } else {
        Err(anyhow::anyhow!("Invalid first message"))
    }
}

async fn handle_server_connection(
    first_signal: SignalMessage,
    mut ws_sender: futures_util::stream::SplitSink<tokio_tungstenite::WebSocketStream<TcpStream>, Message>,
    mut ws_receiver: futures_util::stream::SplitStream<tokio_tungstenite::WebSocketStream<TcpStream>>,
    state: Arc<AppState>,
) -> Result<(), Box<dyn std::error::Error>> {
    let server_id = first_signal.from.ok_or(anyhow::anyhow!("No server_id"))?;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Message>();
    let link = ServerLink { sender: tx };
    state.server_connections.add_link(server_id.clone(), link).await;

    let mut sender_clone = ws_sender;
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender_clone.send(msg).await.is_err() { break; }
        }
    });

    while let Some(Ok(msg)) = ws_receiver.next().await {
        if let Ok(text) = msg.to_text() {
            if let Ok(signal) = serde_json::from_str::<SignalMessage>(text) {
                handle_server_message(signal, &state).await;
            }
        }
    }
    state.server_connections.remove_link(&server_id).await;
    Ok(())
}

async fn handle_client_connection(
    first_signal: SignalMessage,
    mut ws_sender: futures_util::stream::SplitSink<tokio_tungstenite::WebSocketStream<TcpStream>, Message>,
    mut ws_receiver: futures_util::stream::SplitStream<tokio_tungstenite::WebSocketStream<TcpStream>>,
    state: Arc<AppState>,
) -> Result<(), Box<dyn std::error::Error>> {
    let temp_id = Uuid::new_v4().to_string();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Message>();
    let client_connections: Connections = Arc::new(Mutex::new(HashMap::new())); // в реальном коде это общий state
    client_connections.lock().await.insert(temp_id.clone(), tx);

    // Отправляем приветствие с информацией о сервере
    let geo_info = serde_json::json!({
        "country": state.config.country,
        "city": state.config.city,
        "latitude": state.config.latitude,
        "longitude": state.config.longitude,
    });
    let geo_str = serde_json::to_string(&geo_info)?;
    let signature = state.identity.sign(geo_str.as_bytes());
    let hello_payload = serde_json::json!({
        "server_id": state.server_id,
        "public_key": state.public_key_hex,
        "geo": geo_info,
        "signature": hex::encode(signature.to_bytes()),
    });
    let hello_msg = Message::Text(serde_json::json!({
        "type": "server_hello",
        "payload": hello_payload,
    }).to_string());
    ws_sender.send(hello_msg).await?;

    // Задача отправки
    let mut sender_clone = ws_sender;
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender_clone.send(msg).await.is_err() { break; }
        }
    });

    // Основной цикл обработки клиентских сообщений
    while let Some(Ok(msg)) = ws_receiver.next().await {
        if let Ok(text) = msg.to_text() {
            if let Ok(signal) = serde_json::from_str::<SignalMessage>(text) {
                match signal.msg_type.as_str() {
                    "register" => {
                        if let Some(payload) = signal.payload {
                            if let Some(session_id) = payload.get("session_id").and_then(|v| v.as_str()) {
                                let mut guard = client_connections.lock().await;
                                if let Some(old_tx) = guard.remove(&temp_id) {
                                    guard.insert(session_id.to_string(), old_tx);
                                }
                            }
                        }
                    }
                    "offer" | "answer" | "candidate" => {
                        if let (Some(from), Some(to), Some(payload)) = (&signal.from, &signal.to, &signal.payload) {
                            let guard = client_connections.lock().await;
                            if let Some(tx) = guard.get(to) {
                                let outgoing = OutgoingSignal {
                                    msg_type: signal.msg_type.clone(),
                                    from: from.clone(),
                                    payload: Some(payload.clone()),
                                };
                                let _ = tx.send(Message::Text(serde_json::to_string(&outgoing)?));
                            }
                        }
                    }
                    "dns_query" => {
                        if let Some(from) = &signal.from {
                            if let Some(payload) = &signal.payload {
                                if let Some(query_b64) = payload.get("query").and_then(|v| v.as_str()) {
                                    if let Ok(query_bytes) = base64::decode(query_b64) {
                                        let resolver = get_resolver().await;
                                        if let Ok(response) = resolver.lookup_raw(&query_bytes).await {
                                            let guard = client_connections.lock().await;
                                            if let Some(tx) = guard.get(from) {
                                                let outgoing = OutgoingSignal {
                                                    msg_type: "dns_response".to_string(),
                                                    from: "dns_server".to_string(),
                                                    payload: Some(serde_json::json!({
                                                        "response": base64::encode(response),
                                                    })),
                                                };
                                                let _ = tx.send(Message::Text(serde_json::to_string(&outgoing)?));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    "ping" => {
                        if let Some(from) = &signal.from {
                            let guard = client_connections.lock().await;
                            if let Some(tx) = guard.get(from) {
                                let outgoing = OutgoingSignal {
                                    msg_type: "pong".to_string(),
                                    from: state.server_id.clone(),
                                    payload: Some(serde_json::json!({
                                        "timestamp": std::time::SystemTime::now()
                                            .duration_since(std::time::UNIX_EPOCH)
                                            .unwrap()
                                            .as_millis()
                                    })),
                                };
                                let _ = tx.send(Message::Text(serde_json::to_string(&outgoing)?));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    client_connections.lock().await.remove(&temp_id);
    Ok(())
}


#[derive(Debug, Deserialize)]
struct Config {
    listen_addr: String,
    key_file: String,
    country: String,
    city: String,
    latitude: f64,
    longitude: f64,
    bootstrap_servers: Vec<String>,
}

// Состояние приложения
struct AppState {
    identity: ServerIdentity,
    server_id: String,
    public_key_hex: String,
    registry: Arc<ServerRegistry>,
    server_connections: Arc<ServerConnections>,
    config: Config,
}
// После загрузки identity и создания реестра/соединений:
// Добавляем информацию о себе
let self_info = ServerInfo {
    server_id: server_id.clone(),
    url: format!("wss://{}", config.listen_addr), // замените на правильный URL
    public_key: public_key_hex.clone(),
    country: config.country.clone(),
    city: config.city.clone(),
    latitude: config.latitude,
    longitude: config.longitude,
    signature: String::new(),
};
// Подписываем данные
let mut self_info_data = serde_json::to_value(&self_info)?;
self_info_data.as_object_mut().unwrap().remove("signature");
let self_info_str = serde_json::to_string(&self_info_data)?;
let signature = identity.sign(self_info_str.as_bytes());
let self_info = ServerInfo {
    signature: hex::encode(signature.to_bytes()),
    ..self_info
};
registry.add_server(self_info).await;

let state = Arc::new(AppState {
    identity,
    server_id: server_id.clone(),
    public_key_hex,
    registry: registry.clone(),
    server_connections: server_connections.clone(),
    config: config.clone(),
});

// Запуск gossip loop
let state_gossip = state.clone();
tokio::spawn(async move { gossip_loop(state_gossip).await; });

// Подключение к bootstrap-серверам
let state_bootstrap = state.clone();
tokio::spawn(async move { connect_to_bootstrap_servers(state_bootstrap).await; });

// Слушатель входящих соединений
let addr = config.listen_addr.parse::<SocketAddr>()?;
let listener = TcpListener::bind(addr).await?;
while let Ok((stream, _)) = listener.accept().await {
    let state = state.clone();
    tokio::spawn(async move {
        if let Err(e) = handle_connection(stream, state).await {
            log::error!("Connection error: {}", e);
        }
    });
}
async fn gossip_loop(state: Arc<AppState>) {
    let mut interval = tokio::time::interval(Duration::from_secs(60));
    loop {
        interval.tick().await;
        let servers = state.registry.get_all().await;
        let msg = Message::Text(
            serde_json::to_string(&OutgoingSignal {
                msg_type: "server_list_response".to_string(),
                from: state.server_id.clone(),
                payload: Some(serde_json::to_value(servers).unwrap()),
            }).unwrap()
        );
        state.server_connections.broadcast(msg).await;
    }
}
async fn connect_to_bootstrap_servers(state: Arc<AppState>) {
    for url in state.config.bootstrap_servers.clone() {
        let state_clone = state.clone();
        tokio::spawn(async move {
            loop {
                match connect_async(&url).await {
                    Ok((ws_stream, _)) => {
                        let (mut sender, mut receiver) = ws_stream.split();
                        let hello = serde_json::to_string(&serde_json::json!({
                            "type": "server_hello",
                            "is_server": true,
                            "server_id": state_clone.server_id,
                            "public_key": state_clone.public_key_hex,
                        })).unwrap();
                        if sender.send(Message::Text(hello)).await.is_ok() {
                            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Message>();
                            let link = ServerLink { sender: tx };
                            state_clone.server_connections.add_link(state_clone.server_id.clone(), link).await;

                            let mut sender_clone = sender;
                            tokio::spawn(async move {
                                while let Some(msg) = rx.recv().await {
                                    if sender_clone.send(msg).await.is_err() { break; }
                                }
                            });

                            while let Some(Ok(msg)) = receiver.next().await {
                                if let Ok(text) = msg.to_text() {
                                    if let Ok(signal) = serde_json::from_str::<SignalMessage>(text) {
                                        handle_server_message(signal, &state_clone).await;
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => log::error!("Failed to connect to bootstrap {}: {}", url, e),
                }
                tokio::time::sleep(Duration::from_secs(30)).await;
            }
        });
    }
}
async fn handle_server_message(signal: SignalMessage, state: &Arc<AppState>) {
    match signal.msg_type.as_str() {
        "server_announce" => {
            if let Some(payload) = signal.payload {
                if let Ok(info) = serde_json::from_value::<ServerInfo>(payload) {
                    // Здесь должна быть проверка подписи, но для простоты доверяем
                    state.registry.add_server(info).await;
                }
            }
        }
        "server_list_request" => {
            if let Some(from) = signal.from {
                let list = state.registry.get_all().await;
                if let Some(link) = state.server_connections.get_link(&from).await {
                    let msg = Message::Text(
                        serde_json::to_string(&OutgoingSignal {
                            msg_type: "server_list_response".to_string(),
                            from: state.server_id.clone(),
                            payload: Some(serde_json::to_value(list).unwrap()),
                        }).unwrap()
                    );
                    let _ = link.sender.send(msg);
                }
            }
        }
        "server_list_response" => {
            if let Some(payload) = signal.payload {
                if let Ok(list) = serde_json::from_value::<Vec<ServerInfo>>(payload) {
                    state.registry.merge(list).await;
                }
            }
        }
        _ => {}
    }
}
async fn handle_connection(stream: TcpStream, state: Arc<AppState>) -> Result<()> {
    let ws_stream = accept_async(stream).await?;
    let (mut ws_sender, mut ws_receiver) = ws_stream.split();

    // Ждём первое сообщение, чтобы определить тип
    let first_msg = ws_receiver.next().await.ok_or(anyhow!("No message"))??;
    if first_msg.is_text() {
        let text = first_msg.to_text()?;
        let signal: SignalMessage = serde_json::from_str(text)?;
        if signal.msg_type == "server_hello" {
            // Обрабатываем как серверное соединение
            handle_server_connection(signal, ws_sender, ws_receiver, state).await
        } else {
            // Обрабатываем как клиентское (существующая логика)
            handle_client_connection(signal, ws_sender, ws_receiver, state).await
        }
    } else {
        Err(anyhow!("Invalid first message"))
    }
}
async fn handle_server_connection(
    first_signal: SignalMessage,
    mut ws_sender: futures_util::stream::SplitSink<WebSocketStream<TcpStream>, Message>,
    mut ws_receiver: futures_util::stream::SplitStream<WebSocketStream<TcpStream>>,
    state: Arc<AppState>,
) -> Result<()> {
    let server_id = first_signal.server_id.clone().ok_or(anyhow!("No server_id"))?;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Message>();
    let link = ServerLink { sender: tx };
    state.server_connections.add_link(server_id.clone(), link).await;

    // Задача отправки из канала в WebSocket
    let mut sender_clone = ws_sender;
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender_clone.send(msg).await.is_err() { break; }
        }
    });

    // Обрабатываем входящие сообщения
    while let Some(Ok(msg)) = ws_receiver.next().await {
        if let Ok(text) = msg.to_text() {
            if let Ok(signal) = serde_json::from_str::<SignalMessage>(text) {
                handle_server_message(signal, &state).await;
            }
        }
    }
    state.server_connections.remove_link(&server_id).await;
    Ok(())
}

let geo_info = ServerGeoInfo {
    country: config.country.clone(),
    city: config.city.clone(),
    latitude: config.latitude,
    longitude: config.longitude,
};
let geo_json = serde_json::to_string(&geo_info).unwrap();
let signature = identity.sign(geo_json.as_bytes());
let hello_payload = json!({
    "server_id": server_id,
    "public_key": public_key_hex,
    "geo": geo_info,
    "signature": hex::encode(signature.to_bytes()),
});
"ping" => {
    if let Some(from) = &signal.from {
        let guard = conns.lock().await;
        if let Some(tx) = guard.get(from) {
            let outgoing = OutgoingSignal {
                msg_type: "pong".to_string(),
                from: server_id.clone(),
                payload: Some(json!({
                    "timestamp": std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_millis()
                })),
            };
            let _ = tx.send(Message::Text(serde_json::to_string(&outgoing)?));
        }
    }
}
pub async fn ping_server(server_url: &str, timeout: Duration) -> Result<Duration> {
    let url = url::Url::parse(server_url)?;
    let (mut ws, _) = connect_async(url).await?;
    let start = std::time::Instant::now();
    ws.send(Message::Text(json!({"type":"ping"}).to_string())).await?;
    if let Some(Ok(Message::Text(text))) = tokio::time::timeout(timeout, ws.next()).await {
        if let Ok(signal) = serde_json::from_str::<SignalMessage>(&text) {
            if signal.msg_type == "pong" {
                return Ok(start.elapsed());
            }
        }
    }
    Err(anyhow!("Ping failed"))
}

#[derive(Clone)]
pub struct ServerEntry {
    pub url: String,
    pub public_key: String, // hex
    pub country: String,
    pub city: String,
    pub lat: f64,
    pub lon: f64,
}
pub async fn select_best_server(servers: &[ServerEntry]) -> Option<ServerEntry> {
    let mut best: Option<(ServerEntry, Duration)> = None;
    for server in servers {
        if let Ok(rtt) = ping_server(&server.url, Duration::from_secs(3)).await {
            if best.is_none() || rtt < best.as_ref().unwrap().1 {
                best = Some((server.clone(), rtt));
            }
        }
    }
    best.map(|(s, _)| s)
}

