use anyhow::{Result, anyhow};
use std::sync::Arc;
use tokio::sync::Mutex;
use webrtc::api::APIBuilder;
use webrtc::api::media_engine::MediaEngine;
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;
use webrtc::data_channel::RTCDataChannel;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::ice_transport::ice_candidate::RTCIceCandidate;
use serde_json::json;
use std::time::Duration;
use crate::signaling_client::{SignalingClient, SignalMessage};
use crate::onion::process_onion_layer;
use crate::crypto::get_my_x25519_secret;

pub struct WebRtcTunnel {
    peer_connection: Arc<RTCPeerConnection>,
    data_channel: Option<Arc<RTCDataChannel>>,
    is_offerer: bool,
    signaling: Option<Arc<SignalingClient>>,
    remote_peer_id: Option<String>,
    signal_tx: tokio::sync::mpsc::UnboundedSender<String>,
    signal_rx: tokio::sync::Mutex<tokio::sync::mpsc::UnboundedReceiver<String>>,
}

impl WebRtcTunnel {
    pub async fn new(is_offerer: bool, stun_server: &str) -> Result<Self> {
        let mut media_engine = MediaEngine::default();
        media_engine.register_default_codecs()?;
        let api = APIBuilder::new().with_media_engine(media_engine).build();
        let config = RTCConfiguration {
            ice_servers: vec![RTCIceServer { urls: vec![stun_server.to_string()], ..Default::default() }],
            ..Default::default()
        };
        let peer_connection = Arc::new(api.new_peer_connection(config).await?);
        let (signal_tx, signal_rx) = tokio::sync::mpsc::unbounded_channel();

        peer_connection.on_ice_candidate(Box::new(move |candidate| {
            let tx = signal_tx.clone();
            Box::pin(async move {
                if let Some(c) = candidate {
                    if let Ok(json) = c.to_json() {
                        let _ = tx.send(format!("ICE:{}", json));
                    }
                } else {
                    let _ = tx.send("ICE-END".to_string());
                }
            })
        }));

        let (dc_tx, mut dc_rx) = tokio::sync::mpsc::unbounded_channel::<Arc<RTCDataChannel>>();
        peer_connection.on_data_channel(Box::new(move |dc| {
            let _ = dc_tx.send(dc);
            Box::pin(async {})
        }));

        let mut tunnel = WebRtcTunnel {
            peer_connection,
            data_channel: None,
            is_offerer,
            signaling: None,
            remote_peer_id: None,
            signal_tx,
            signal_rx: Mutex::new(signal_rx),
        };

        if is_offerer {
            let data_channel = tunnel.peer_connection.create_data_channel("data", None).await?;
            tunnel.data_channel = Some(data_channel.clone());
            tunnel.setup_data_channel_handlers(&data_channel)?;
        } else if let Some(dc) = dc_rx.recv().await {
            tunnel.data_channel = Some(dc.clone());
            tunnel.setup_data_channel_handlers(&dc)?;
        }

        Ok(tunnel)
    }

    pub async fn new_with_signaling(
        is_offerer: bool,
        stun_server: &str,
        signaling: Arc<SignalingClient>,
        remote_peer_id: String,
    ) -> Result<Self> {
        let mut tunnel = Self::new(is_offerer, stun_server).await?;
        tunnel.signaling = Some(signaling);
        tunnel.remote_peer_id = Some(remote_peer_id);
        tunnel.spawn_signal_handler();
        Ok(tunnel)
    }

    fn setup_data_channel_handlers(&self, dc: &Arc<RTCDataChannel>) -> Result<()> {
        dc.on_open(Box::new(|| Box::pin(async { log::info!("DataChannel opened"); })));
        dc.on_message(Box::new(|msg| {
            let dc_clone = dc.clone();
            Box::pin(async move {
                if let webrtc::data_channel::DataChannelMessage::Binary(data) = msg.data {
                    if let Err(e) = handle_incoming_onion(&data, dc_clone).await {
                        log::warn!("Onion processing failed: {}", e);
                    }
                }
            })
        }));
        Ok(())
    }

    async fn handle_incoming_onion(data: &[u8], dc: Arc<RTCDataChannel>) -> Result<()> {
        let xsecret = get_my_x25519_secret()?;
        let (next_hop, remaining) = process_onion_layer(&xsecret, data)?;

        if next_hop.contains(':') {
            let stream = tokio::net::TcpStream::connect(&next_hop).await?;
            // Здесь нужно реализовать пересылку между DataChannel и TcpStream
            let _ = dc.send(&webrtc::data_channel::DataChannelMessage::Binary(b"connected".to_vec())).await;
        } else {
            let next_tunnel = get_tunnel_for_peer(&next_hop).await?;
            if let Some(dc_next) = &next_tunnel.data_channel {
                dc_next.send(&webrtc::data_channel::DataChannelMessage::Binary(remaining)).await?;
            }
        }
        Ok(())
    }

    fn spawn_signal_handler(&self) {
        let signaling = self.signaling.clone().unwrap();
        let pc = self.peer_connection.clone();
        let remote_peer = self.remote_peer_id.clone().unwrap();
        let is_offerer = self.is_offerer;

        tokio::spawn(async move {
            loop {
                if let Some(msg) = signaling.receive().await {
                    match msg.msg_type.as_str() {
                        "offer" if !is_offerer => {
                            if let Some(payload) = msg.payload {
                                if let Some(sdp) = payload.as_str() {
                                    let _ = pc.set_remote_description(RTCSessionDescription::offer(sdp.to_string()).unwrap()).await;
                                    let answer = pc.create_answer(None).await.unwrap();
                                    let _ = pc.set_local_description(answer.clone()).await;
                                    signaling.send(&remote_peer, "answer", json!(answer.sdp));
                                }
                            }
                        }
                        "answer" if is_offerer => {
                            if let Some(payload) = msg.payload {
                                if let Some(sdp) = payload.as_str() {
                                    let _ = pc.set_remote_description(RTCSessionDescription::answer(sdp.to_string()).unwrap()).await;
                                }
                            }
                        }
                        "candidate" => {
                            if let Some(payload) = msg.payload {
                                if let Some(cand_str) = payload.as_str() {
                                    if let Ok(cand) = RTCIceCandidate::from_json(cand_str) {
                                        let _ = pc.add_ice_candidate(cand).await;
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        });
    }

    pub async fn create_offer(&self) -> Result<String> {
        let offer = self.peer_connection.create_offer(None).await?;
        self.peer_connection.set_local_description(offer.clone()).await?;
        if let (Some(sig), Some(remote)) = (&self.signaling, &self.remote_peer_id) {
            sig.send(remote, "offer", json!(offer.sdp));
        }
        Ok(offer.sdp)
    }

    pub async fn set_remote_sdp(&self, sdp: &str) -> Result<()> {
        let desc = RTCSessionDescription::offer(sdp.to_string())?;
        self.peer_connection.set_remote_description(desc).await?;
        Ok(())
    }

    pub async fn create_answer(&self) -> Result<String> {
        let answer = self.peer_connection.create_answer(None).await?;
        self.peer_connection.set_local_description(answer.clone()).await?;
        if let (Some(sig), Some(remote)) = (&self.signaling, &self.remote_peer_id) {
            sig.send(remote, "answer", json!(answer.sdp));
        }
        Ok(answer.sdp)
    }

    pub async fn add_remote_candidate(&self, candidate_str: &str) -> Result<()> {
        let candidate = RTCIceCandidate::from_json(candidate_str)?;
        self.peer_connection.add_ice_candidate(candidate).await?;
        Ok(())
    }

    pub async fn send_data(&self, data: &[u8]) -> Result<()> {
        if let Some(dc) = &self.data_channel {
            dc.send(&webrtc::data_channel::DataChannelMessage::Binary(data.to_vec())).await?;
            Ok(())
        } else {
            Err(anyhow!("DataChannel not ready"))
        }
    }

    pub async fn is_connected(&self) -> bool {
        self.peer_connection.connection_state() == RTCPeerConnectionState::Connected
    }
}

async fn get_tunnel_for_peer(peer_id: &str) -> Result<Arc<WebRtcTunnel>> {
    // Здесь должна быть логика получения активного туннеля к указанному пиру.
    // Для простоты возвращаем ошибку.
    Err(anyhow!("Tunnel to peer {} not available", peer_id))
}
pub struct WebRtcTunnel {
    peer_connection: Arc<RTCPeerConnection>,
    data_channel: Option<Arc<RTCDataChannel>>,
    is_offerer: bool,
    signaling: Option<Arc<SignalingClient>>,
    remote_peer_id: Option<String>,
    signal_tx: tokio::sync::mpsc::UnboundedSender<String>,
    signal_rx: tokio::sync::Mutex<tokio::sync::mpsc::UnboundedReceiver<String>>,
}

impl WebRtcTunnel {
    pub async fn new(is_offerer: bool, stun_server: &str) -> Result<Self> {
        let mut media_engine = MediaEngine::default();
        media_engine.register_default_codecs()?;
        let api = APIBuilder::new().with_media_engine(media_engine).build();
        let config = RTCConfiguration {
            ice_servers: vec![RTCIceServer { urls: vec![stun_server.to_string()], ..Default::default() }],
            ..Default::default()
        };
        let peer_connection = Arc::new(api.new_peer_connection(config).await?);
        let (signal_tx, signal_rx) = tokio::sync::mpsc::unbounded_channel();

        peer_connection.on_ice_candidate(Box::new(move |candidate| {
            let tx = signal_tx.clone();
            Box::pin(async move {
                if let Some(c) = candidate {
                    if let Ok(json) = c.to_json() {
                        let _ = tx.send(format!("ICE:{}", json));
                    }
                } else {
                    let _ = tx.send("ICE-END".to_string());
                }
            })
        }));

        let (dc_tx, mut dc_rx) = tokio::sync::mpsc::unbounded_channel::<Arc<RTCDataChannel>>();
        peer_connection.on_data_channel(Box::new(move |dc| {
            let _ = dc_tx.send(dc);
            Box::pin(async {})
        }));

        let mut tunnel = WebRtcTunnel {
            peer_connection,
            data_channel: None,
            is_offerer,
            signaling: None,
            remote_peer_id: None,
            signal_tx,
            signal_rx: Mutex::new(signal_rx),
        };

        if is_offerer {
            let data_channel = tunnel.peer_connection.create_data_channel("data", None).await?;
            tunnel.data_channel = Some(data_channel.clone());
            tunnel.setup_data_channel_handlers(&data_channel)?;
        } else if let Some(dc) = dc_rx.recv().await {
            tunnel.data_channel = Some(dc.clone());
            tunnel.setup_data_channel_handlers(&dc)?;
        }

        Ok(tunnel)
    }

    pub async fn new_with_signaling(
        is_offerer: bool,
        stun_server: &str,
        signaling: Arc<SignalingClient>,
        remote_peer_id: String,
    ) -> Result<Self> {
        let mut tunnel = Self::new(is_offerer, stun_server).await?;
        tunnel.signaling = Some(signaling);
        tunnel.remote_peer_id = Some(remote_peer_id);
        tunnel.spawn_signal_handler();
        Ok(tunnel)
    }

    fn setup_data_channel_handlers(&self, dc: &Arc<RTCDataChannel>) -> Result<()> {
        dc.on_open(Box::new(|| Box::pin(async { log::info!("DataChannel opened"); })));
        dc.on_message(Box::new(|msg| Box::pin(async move {
            log::info!("Received message: {:?}", msg.data);
        })));
        Ok(())
    }

    fn spawn_signal_handler(&self) {
        let signaling = self.signaling.clone().unwrap();
        let pc = self.peer_connection.clone();
        let remote_peer = self.remote_peer_id.clone().unwrap();
        let is_offerer = self.is_offerer;

        tokio::spawn(async move {
            loop {
                if let Some(msg) = signaling.receive().await {
                    match msg.msg_type.as_str() {
                        "offer" if !is_offerer => {
                            if let Some(payload) = msg.payload {
                                if let Some(sdp) = payload.as_str() {
                                    let _ = pc.set_remote_description(RTCSessionDescription::offer(sdp.to_string()).unwrap()).await;
                                    let answer = pc.create_answer(None).await.unwrap();
                                    let _ = pc.set_local_description(answer.clone()).await;
                                    signaling.send(&remote_peer, "answer", json!(answer.sdp));
                                }
                            }
                        }
                        "answer" if is_offerer => {
                            if let Some(payload) = msg.payload {
                                if let Some(sdp) = payload.as_str() {
                                    let _ = pc.set_remote_description(RTCSessionDescription::answer(sdp.to_string()).unwrap()).await;
                                }
                            }
                        }
                        "candidate" => {
                            if let Some(payload) = msg.payload {
                                if let Some(cand_str) = payload.as_str() {
                                    if let Ok(cand) = RTCIceCandidate::from_json(cand_str) {
                                        let _ = pc.add_ice_candidate(cand).await;
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        });
    }

    pub async fn create_offer(&self) -> Result<String> {
        let offer = self.peer_connection.create_offer(None).await?;
        self.peer_connection.set_local_description(offer.clone()).await?;
        if let (Some(sig), Some(remote)) = (&self.signaling, &self.remote_peer_id) {
            sig.send(remote, "offer", json!(offer.sdp));
        }
        Ok(offer.sdp)
    }

    pub async fn set_remote_sdp(&self, sdp: &str) -> Result<()> {
        let desc = RTCSessionDescription::offer(sdp.to_string())?;
        self.peer_connection.set_remote_description(desc).await?;
        Ok(())
    }

    pub async fn create_answer(&self) -> Result<String> {
        let answer = self.peer_connection.create_answer(None).await?;
        self.peer_connection.set_local_description(answer.clone()).await?;
        if let (Some(sig), Some(remote)) = (&self.signaling, &self.remote_peer_id) {
            sig.send(remote, "answer", json!(answer.sdp));
        }
        Ok(answer.sdp)
    }

    pub async fn add_remote_candidate(&self, candidate_str: &str) -> Result<()> {
        let candidate = RTCIceCandidate::from_json(candidate_str)?;
        self.peer_connection.add_ice_candidate(candidate).await?;
        Ok(())
    }

    pub async fn send_data(&self, data: &[u8]) -> Result<()> {
        if let Some(dc) = &self.data_channel {
            dc.send(&webrtc::data_channel::DataChannelMessage::Binary(data.to_vec())).await?;
            Ok(())
        } else {
            Err(anyhow!("DataChannel not ready"))
        }
    }

    pub async fn is_connected(&self) -> bool {
        self.peer_connection.connection_state() == RTCPeerConnectionState::Connected
    }
}
