use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use tokio::runtime::Runtime;
use serde_json::json;

mod dns;
mod socks;
mod scanner;
mod protocols;
mod blockchain;
mod crypto;
mod p2p;

use protocols::{ProtocolManager, ProtocolStatus};
use blockchain::{Blockchain, Identity};

static RT: Lazy<Runtime> = Lazy::new(|| {
    Runtime::new().expect("Failed to create Tokio runtime")
});

struct Engine {
    protocol_manager: ProtocolManager,
    blockchain: Option<Blockchain>,
    identity: Option<Identity>,
    dns_mode: String,
}

static ENGINE: Lazy<Mutex<Option<Engine>>> = Lazy::new(|| Mutex::new(None));

// ========== FFI: Инициализация ==========
#[no_mangle]
pub extern "C" fn opendpn_init(config_json: *const c_char) -> c_int {
    if config_json.is_null() { return -1; }
    let cfg_str = unsafe { CStr::from_ptr(config_json).to_str().unwrap_or("{}") };

    let config: serde_json::Value = match serde_json::from_str(cfg_str) {
        Ok(v) => v,
        Err(_) => return -2,
    };

    let result = RT.block_on(async {
        let mut pm = ProtocolManager::new();
        pm.initialize_all(&config).await;

        let identity = if config.get("generate_identity").and_then(|v| v.as_bool()).unwrap_or(false) {
            Some(Identity::generate())
        } else {
            None
        };

        let engine = Engine {
            protocol_manager: pm,
            blockchain: None,
            identity,
            dns_mode: config.get("dns_mode").and_then(|v| v.as_str()).unwrap_or("doh").to_string(),
        };

        *ENGINE.lock() = Some(engine);
        Ok::<_, Box<dyn std::error::Error>>(())
    });

    match result {
        Ok(_) => 0,
        Err(_) => -3,
    }
}

// ========== FFI: Статус всех протоколов ==========
#[no_mangle]
pub extern "C" fn opendpn_get_status() -> *mut c_char {
    let guard = ENGINE.lock();
    let status = match guard.as_ref() {
        Some(engine) => {
            let protocols = engine.protocol_manager.get_all_status();
            json!({
                "dns_mode": engine.dns_mode,
                "protocols": protocols,
                "identity": engine.identity.as_ref().map(|i| i.node_id.clone()),
                "active_routes": engine.protocol_manager.active_routes(),
            }).to_string()
        },
        None => r#"{"error":"not_initialized"}"#.to_string(),
    };
    CString::new(status).unwrap().into_raw()
}

// ========== FFI: DNS ==========
#[no_mangle]
pub extern "C" fn opendpn_set_dns_mode(mode: c_int) -> c_int {
    let mut guard = ENGINE.lock();
    if let Some(engine) = guard.as_mut() {
        engine.dns_mode = match mode {
            0 => "plain",
            1 => "doh",
            2 => "dot",
            _ => return -1,
        }.to_string();
    }
    0
}

#[no_mangle]
pub extern "C" fn opendpn_resolve_dns(hostname: *const c_char) -> *mut c_char {
    if hostname.is_null() { return CString::new("[]").unwrap().into_raw(); }
    let host = unsafe { CStr::from_ptr(hostname).to_str().unwrap_or("") };

    let result = RT.block_on(async {
        dns::resolve_doh(host).await.unwrap_or_default()
    });

    CString::new(json!(result).to_string()).unwrap().into_raw()
}

// ========== FFI: SOCKS5 ==========
#[no_mangle]
pub extern "C" fn opendpn_start_socks(bind_host: *const c_char, port: u16) -> c_int {
    let host = unsafe { CStr::from_ptr(bind_host).to_str().unwrap_or("127.0.0.1") };
    let addr = format!("{}:{}", host, port);
    RT.spawn(async move {
        if let Err(e) = socks::run_socks_server(&addr).await {
            eprintln!("[SOCKS5] Error: {}", e);
        }
    });
    0
}

// ========== FFI: Сканер ==========
#[no_mangle]
pub extern "C" fn opendpn_start_scan() -> c_int {
    RT.spawn(async {
        scanner::scan_all().await;
    });
    0
}

#[no_mangle]
pub extern "C" fn opendpn_get_scan_results() -> *mut c_char {
    let results = scanner::get_results_json();
    CString::new(results).unwrap().into_raw()
}

// ========== FFI: Tor ==========
#[no_mangle]
pub extern "C" fn opendpn_tor_connect(proxy_host: *const c_char, proxy_port: u16) -> c_int {
    let host = unsafe { CStr::from_ptr(proxy_host).to_str().unwrap_or("127.0.0.1") };
    let addr = format!("{}:{}", host, proxy_port);

    let mut guard = ENGINE.lock();
    if let Some(engine) = guard.as_mut() {
        RT.block_on(async {
            engine.protocol_manager.tor.connect_via_socks(&addr).await.ok();
        });
    }
    0
}

#[no_mangle]
pub extern "C" fn opendpn_tor_get_status() -> c_int {
    let guard = ENGINE.lock();
    if let Some(engine) = guard.as_ref() {
        if engine.protocol_manager.tor.is_available() { 1 } else { 0 }
    } else { -1 }
}

// ========== FFI: I2P ==========
#[no_mangle]
pub extern "C" fn opendpn_i2p_connect(sam_host: *const c_char, sam_port: u16) -> c_int {
    let host = unsafe { CStr::from_ptr(sam_host).to_str().unwrap_or("127.0.0.1") };
    let mut guard = ENGINE.lock();
    if let Some(engine) = guard.as_mut() {
        RT.block_on(async {
            engine.protocol_manager.i2p.connect_sam(host, sam_port).await.ok();
        });
    }
    0
}

#[no_mangle]
pub extern "C" fn opendpn_i2p_get_status() -> c_int {
    let guard = ENGINE.lock();
    if let Some(engine) = guard.as_ref() {
        if engine.protocol_manager.i2p.is_available() { 1 } else { 0 }
    } else { -1 }
}

// ========== FFI: MTProto ==========
#[no_mangle]
pub extern "C" fn opendpn_mtproto_add_proxy(host: *const c_char, port: u16, secret: *const c_char) -> c_int {
    let h = unsafe { CStr::from_ptr(host).to_str().unwrap_or("") };
    let s = unsafe { CStr::from_ptr(secret).to_str().unwrap_or("") };
    let mut guard = ENGINE.lock();
    if let Some(engine) = guard.as_mut() {
        RT.block_on(async {
            engine.protocol_manager.mtproto.add_proxy(h, port, s).await.ok();
        });
    }
    0
}

#[no_mangle]
pub extern "C" fn opendpn_mtproto_get_status() -> c_int {
    let guard = ENGINE.lock();
    if let Some(engine) = guard.as_ref() {
        if engine.protocol_manager.mtproto.is_available() { 1 } else { 0 }
    } else { -1 }
}

// ========== FFI: P2P ==========
#[no_mangle]
pub extern "C" fn opendpn_p2p_bootstrap(bootstrap_addr: *const c_char) -> c_int {
    let addr = unsafe { CStr::from_ptr(bootstrap_addr).to_str().unwrap_or("") };
    let mut guard = ENGINE.lock();
    if let Some(engine) = guard.as_mut() {
        RT.block_on(async {
            engine.protocol_manager.p2p.add_bootstrap(addr).await.ok();
        });
    }
    0
}

#[no_mangle]
pub extern "C" fn opendpn_p2p_get_peers() -> *mut c_char {
    let guard = ENGINE.lock();
    let peers = if let Some(engine) = guard.as_ref() {
        json!(engine.protocol_manager.p2p.get_peers()).to_string()
    } else {
        "[]".to_string()
    };
    CString::new(peers).unwrap().into_raw()
}

// ========== FFI: Блокчейн / Identity ==========
#[no_mangle]
pub extern "C" fn opendpn_generate_identity() -> *mut c_char {
    let id = Identity::generate();
    let json = json!({
        "node_id": id.node_id,
        "ed25519_pub": hex::encode(&id.ed25519_public),
        "created_at": id.created_at,
    }).to_string();
    CString::new(json).unwrap().into_raw()
}

#[no_mangle]
pub extern "C" fn opendpn_sign_message(message: *const c_char) -> *mut c_char {
    let msg = unsafe { CStr::from_ptr(message).to_str().unwrap_or("") };
    let guard = ENGINE.lock();
    let sig = if let Some(engine) = guard.as_ref() {
        engine.identity.as_ref().map(|i| hex::encode(i.sign(msg.as_bytes())))
    } else { None };

    CString::new(json!(sig).to_string()).unwrap().into_raw()
}

// ========== FFI: PQ Crypto ==========
#[no_mangle]
pub extern "C" fn opendpn_pq_generate_kem() -> *mut c_char {
    let (pub_classic, pub_pq, _, _) = crypto::pq::generate_keypair();
    let json = json!({
        "classic_pub": hex::encode(&pub_classic),
        "pq_pub": hex::encode(&pub_pq),
    }).to_string();
    CString::new(json).unwrap().into_raw()
}

// ========== Утилиты ==========
#[no_mangle]
pub extern "C" fn opendpn_free_string(s: *mut c_char) {
    if !s.is_null() {
        unsafe { let _ = CString::from_raw(s); }
    }
}
