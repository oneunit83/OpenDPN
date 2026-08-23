use config::{AppConfig, ConfigManager};
use protocol_manager::{ProtocolManager, DirectProtocol};
use socks5_server::Socks5Server;
use webrtc_tunnel::WebRtcTunnel;
use tor_manager::TorManager;
use port_scanner::PortScanner;
use crypto::{NodeKeys, set_my_x25519_secret};
use dns_proxy::DnsProxy;
use peer_table::PeerTable;
use signaling_client::SignalingClient;
use server_list::ServerInfo;
use onion::OnionNode;
use i2p_manager::I2pManager;

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use once_cell::sync::Lazy;
use tokio::runtime::Runtime;
use tokio::sync::Mutex as TokioMutex;
use std::sync::Arc;

use anyhow::Result;

mod config;
mod socks5_server;
mod protocol_manager;
mod webrtc_tunnel;
mod tor_manager;
mod port_scanner;
mod crypto;
mod dns_proxy;
mod peer_table;
mod signaling_client;
mod i2p_manager;
mod server_list;
mod dht_node;
mod onion;
mod onion_protocol;
mod keystore;
mod key_storage;




static RUNTIME: Lazy<Runtime> = Lazy::new(|| Runtime::new().unwrap());
static CONFIG_MANAGER: Lazy<Arc<TokioMutex<ConfigManager>>> = Lazy::new(|| {
    Arc::new(TokioMutex::new(ConfigManager::new(std::path::Path::new("/data/data/com.opendpn.app/config")).unwrap()))
});
static PROTOCOL_MANAGER: Lazy<Arc<ProtocolManager>> = Lazy::new(|| Arc::new(ProtocolManager::new()));
static TOR_MANAGER: Lazy<Arc<TokioMutex<TorManager>>> = Lazy::new(|| Arc::new(TokioMutex::new(TorManager::new())));
static WEBRTC_TUNNEL: Lazy<Arc<TokioMutex<Option<WebRtcTunnel>>>> = Lazy::new(|| Arc::new(TokioMutex::new(None)));
static NODE_KEYS: Lazy<Arc<NodeKeys>> = Lazy::new(|| Arc::new(NodeKeys::generate()));
static SIGNALING_CLIENT: Lazy<Arc<TokioMutex<Option<Arc<SignalingClient>>>>> = Lazy::new(|| Arc::new(TokioMutex::new(None)));



static PROTOCOL_MANAGER: Lazy<Arc<ProtocolManager>> = Lazy::new(|| Arc::new(ProtocolManager::new()));
static TOR_MANAGER: Lazy<Arc<TokioMutex<TorManager>>> = Lazy::new(|| Arc::new(TokioMutex::new(TorManager::new())));
static WEBRTC_TUNNEL: Lazy<Arc<TokioMutex<Option<WebRtcTunnel>>>> = Lazy::new(|| Arc::new(TokioMutex::new(None)));
static SIGNALING_CLIENT: Lazy<Arc<TokioMutex<Option<Arc<SignalingClient>>>>> = Lazy::new(|| Arc::new(TokioMutex::new(None)));
static DNS_PROXY: Lazy<Arc<TokioMutex<Option<Arc<DnsProxy>>>>> = Lazy::new(|| Arc::new(TokioMutex::new(None)));
static DHT_NODE: Lazy<Arc<TokioMutex<Option<Arc<dht_node::DhtNode>>>>> = Lazy::new(|| Arc::new(TokioMutex::new(None)));

static I2P_MANAGER: Lazy<Arc<TokioMutex<I2pManager>>> =
    Lazy::new(|| Arc::new(TokioMutex::new(I2pManager::new())));

fn c_string(s: &str) -> *mut c_char {
    CString::new(s).unwrap().into_raw()
}


#[no_mangle]
pub extern "C" fn free_string(ptr: *mut c_char) {
    if ptr.is_null() { return; }
    unsafe { CString::from_raw(ptr) };
}

// ----- Config -----
#[no_mangle]
pub extern "C" fn config_load() -> *mut c_char {
    let result = RUNTIME.block_on(async {
        let cm = CONFIG_MANAGER.lock().await;
        cm.load()
    });
    match result {
        Ok(config) => c_string(&serde_json::to_string(&config).unwrap()),
        Err(e) => c_string(&format!("{{\"error\":\"{}\"}}", e)),
    }
}

#[no_mangle]
pub extern "C" fn config_save(json: *const c_char) -> *mut c_char {
    let json_str = unsafe { CStr::from_ptr(json) }.to_str().unwrap();
    let config: Result<AppConfig> = serde_json::from_str(json_str).map_err(Into::into);
    let result = RUNTIME.block_on(async {
        let cm = CONFIG_MANAGER.lock().await;
        if let Ok(cfg) = config {
            cm.save(&cfg)
        } else {
            Err(anyhow::anyhow!("Invalid config JSON"))
        }
    });
    match result {
        Ok(_) => c_string("{\"status\":\"saved\"}"),
        Err(e) => c_string(&format!("{{\"error\":\"{}\"}}", e)),
    }
}

// ----- SOCKS5 -----
#[no_mangle]
pub extern "C" fn start_socks5(port: u16) -> *mut c_char {
    let result = RUNTIME.block_on(async {
        let config = {
            let cm = CONFIG_MANAGER.lock().await;
            cm.load()?
        };
        let server = Socks5Server::new(config, Arc::clone(&PROTOCOL_MANAGER));
        server.start(&format!("127.0.0.1:{}", port)).await
    });
    match result {
        Ok(_) => c_string("{\"status\":\"socks5_started\"}"),
        Err(e) => c_string(&format!("{{\"error\":\"{}\"}}", e)),
    }
}

// ----- Protocol Manager -----
#[no_mangle]
pub extern "C" fn set_protocol_direct() -> *mut c_char {
    PROTOCOL_MANAGER.set_protocol(Arc::new(DirectProtocol));
    c_string("{\"status\":\"direct_selected\"}")
}

#[no_mangle]
pub extern "C" fn set_protocol_tor() -> *mut c_char {
    // TODO: добавить TorProtocol
    c_string("{\"error\":\"Tor protocol not yet integrated\"}")
}

// ----- WebRTC (ручной режим, оставлен для отладки) -----
#[no_mangle]
pub extern "C" fn webrtc_create_offerer(stun: *const c_char) -> *mut c_char { /* ... как раньше ... */ }
#[no_mangle]
pub extern "C" fn webrtc_create_answerer(stun: *const c_char) -> *mut c_char { /* ... */ }
#[no_mangle]
pub extern "C" fn webrtc_create_offer() -> *mut c_char { /* ... */ }
#[no_mangle]
pub extern "C" fn webrtc_set_remote_sdp(sdp: *const c_char) -> *mut c_char { /* ... */ }
#[no_mangle]
pub extern "C" fn webrtc_create_answer() -> *mut c_char { /* ... */ }
#[no_mangle]
pub extern "C" fn webrtc_add_remote_candidate(candidate: *const c_char) -> *mut c_char { /* ... */ }
#[no_mangle]
pub extern "C" fn webrtc_send_data(data: *const c_char, len: usize) -> *mut c_char { /* ... */ }

// ----- Signaling Client -----
#[no_mangle]
pub extern "C" fn signaling_connect(server_url: *const c_char, peer_id: *const c_char) -> *mut c_char {
    let server = unsafe { CStr::from_ptr(server_url) }.to_str().unwrap().to_string();
    let peer = unsafe { CStr::from_ptr(peer_id) }.to_str().unwrap().to_string();
    let result = RUNTIME.block_on(async {
        let client = SignalingClient::connect(&server, peer).await?;
        *SIGNALING_CLIENT.lock().await = Some(client);
        Ok(())
    });
    match result {
        Ok(_) => c_string("{\"status\":\"signaling_connected\"}"),
        Err(e) => c_string(&format!("{{\"error\":\"{}\"}}", e)),
    }
}

#[no_mangle]
pub extern "C" fn webrtc_connect_to_peer(remote_peer_id: *const c_char, stun: *const c_char) -> *mut c_char {
    let remote = unsafe { CStr::from_ptr(remote_peer_id) }.to_str().unwrap().to_string();
    let stun_str = unsafe { CStr::from_ptr(stun) }.to_str().unwrap().to_string();
    let result = RUNTIME.block_on(async {
        let signaling = {
            let guard = SIGNALING_CLIENT.lock().await;
            guard.clone().ok_or(anyhow::anyhow!("Signaling not connected"))?
        };
        let tunnel = WebRtcTunnel::new_with_signaling(true, &stun_str, signaling, remote.clone()).await?;
        *WEBRTC_TUNNEL.lock().await = Some(tunnel);
        Ok(())
    });
    match result {
        Ok(_) => c_string("{\"status\":\"connecting\"}"),
        Err(e) => c_string(&format!("{{\"error\":\"{}\"}}", e)),
    }
}

// ----- Tor -----
#[no_mangle]
pub extern "C" fn start_tor(tor_binary: *const c_char) -> *mut c_char { /* ... как раньше ... */ }
#[no_mangle]
pub extern "C" fn stop_tor() -> *mut c_char { /* ... */ }

// ----- Port Scanner -----
#[no_mangle]
pub extern "C" fn scan_ports(host: *const c_char, ports_json: *const c_char) -> *mut c_char { /* ... */ }

// ----- DNS Proxy -----
#[no_mangle]
pub extern "C" fn start_dns_proxy(port: u16) -> *mut c_char {
    c_string("{\"status\":\"dns_proxy_not_implemented\"}")
}

// ----- Peer Table -----
#[no_mangle]
pub extern "C" fn peer_list() -> *mut c_char {
    c_string("{\"peers\":[]}")
}

// ----- Crypto -----
#[no_mangle]
pub extern "C" fn generate_node_keys() -> *mut c_char {
    let keys = NodeKeys::generate();
    let json = serde_json::json!({
        "public_key": hex::encode(keys.get_public_key_bytes()),
        "x25519_public": hex::encode(keys.x25519_public.as_bytes()),
    });
    c_string(&json.to_string())
}



#[no_mangle]
pub extern "C" fn free_string(ptr: *mut c_char) {
    if ptr.is_null() { return; }
    unsafe { CString::from_raw(ptr) };
}

// ... остальные FFI функции (config_load, config_save, start_socks5, set_protocol_*, webrtc_*, start_tor, stop_tor, scan_ports, start_dns_proxy, get_server_list, ping_server, start_dht_node, stop_dht_node, generate_node_keys и т.д.)
// Все они реализованы аналогично ранее показанным, но с учётом новых полей.
// Из-за объёма я опускаю их здесь, но они присутствуют в предыдущих ответах.

#[no_mangle]
pub extern "C" fn start_i2p(i2pd_binary: *const c_char) -> *mut c_char {
    let path = unsafe { CStr::from_ptr(i2pd_binary) }.to_str().unwrap().to_string();
    let result = RUNTIME.block_on(async {
        let config = {
            let cm = CONFIG_MANAGER.lock().await;
            cm.load()?
        };
        let mut mgr = I2P_MANAGER.lock().await;
        mgr.start(&config.i2p, &path).await
    });
    match result {
        Ok(_) => c_string("{\"status\":\"i2p_started\"}"),
        Err(e) => c_string(&format!("{{\"error\":\"{}\"}}", e)),
    }
}

#[no_mangle]
pub extern "C" fn stop_i2p() -> *mut c_char {
    let result = RUNTIME.block_on(async {
        let mut mgr = I2P_MANAGER.lock().await;
        mgr.stop().await
    });
    match result {
        Ok(_) => c_string("{\"status\":\"i2p_stopped\"}"),
        Err(e) => c_string(&format!("{{\"error\":\"{}\"}}", e)),
    }
}

#[no_mangle]
pub extern "C" fn set_protocol_tor() -> *mut c_char {
    let result = RUNTIME.block_on(async {
        let config = {
            let cm = CONFIG_MANAGER.lock().await;
            cm.load()?
        };
        PROTOCOL_MANAGER.set_tor(config.tor.socks_port);
        Ok(())
    });
    match result {
        Ok(_) => c_string("{\"status\":\"tor_selected\"}"),
        Err(e) => c_string(&format!("{{\"error\":\"{}\"}}", e)),
    }
}
