//const TRUSTED_PUBLIC_KEY_HEX: &str = "hex_публичного_ключа_разработчика";

// ... в начало добавить импорт dns_proxy
mod dns_proxy;
use dns_proxy::DnsProxy;

static DNS_PROXY: Lazy<Arc<TokioMutex<Option<Arc<DnsProxy>>>>> = Lazy::new(|| Arc::new(TokioMutex::new(None)));

// ----- DNS Proxy FFI -----
#[no_mangle]
pub extern "C" fn start_dns_proxy(listen_port: u16) -> *mut c_char {
    let result = RUNTIME.block_on(async {
        let signaling = {
            let guard = SIGNALING_CLIENT.lock().await;
            guard.clone().ok_or(anyhow::anyhow!("Signaling not connected"))?
        };
        let proxy = Arc::new(DnsProxy::new(signaling, &format!("127.0.0.1:{}", listen_port)));
        *DNS_PROXY.lock().await = Some(proxy.clone());
        // Запускаем в фоне
        tokio::spawn(async move {
            let _ = proxy.start().await;
        });
        Ok(())
    });
    match result {
        Ok(_) => c_string("{\"status\":\"dns_proxy_started\"}"),
        Err(e) => c_string(&format!("{{\"error\":\"{}\"}}", e)),
    }
}
