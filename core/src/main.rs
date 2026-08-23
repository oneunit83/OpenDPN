#[derive(Serialize, Deserialize)]
struct ServerGeoInfo {
    country: String,
    city: String,
    latitude: f64,
    longitude: f64,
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
