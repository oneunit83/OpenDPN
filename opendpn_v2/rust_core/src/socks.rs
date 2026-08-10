use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::atomic::{AtomicBool, Ordering};

static RUNNING: AtomicBool = AtomicBool::new(false);

pub async fn run_socks_server(bind: &str) -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(bind).await?;
    println!("[SOCKS5] Listening on {}", bind);
    RUNNING.store(true, Ordering::Relaxed);

    while RUNNING.load(Ordering::Relaxed) {
        let (socket, peer) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(e) = handle_socks5(socket).await {
                eprintln!("[SOCKS5] Peer {} error: {}", peer, e);
            }
        });
    }
    Ok(())
}

async fn handle_socks5(mut client: TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    // Auth greeting
    let mut buf = [0u8; 256];
    let n = client.read(&mut buf).await?;
    if n < 3 || buf[0] != 0x05 { return Err("Invalid version".into()); }

    let nmethods = buf[1] as usize;
    let methods = &buf[2..2+nmethods];
    let auth = if methods.contains(&0x00) { 0x00 } else { 0xFF };
    client.write_all(&[0x05, auth]).await?;
    if auth == 0xFF { return Err("No auth method".into()); }

    // Request
    let n = client.read(&mut buf).await?;
    if n < 4 || buf[0] != 0x05 { return Err("Invalid request".into()); }

    let cmd = buf[1];
    let atyp = buf[3];

    if cmd != 0x01 {
        client.write_all(&[0x05, 0x07, 0x00, 0x01, 0,0,0,0, 0,0]).await?;
        return Ok(());
    }

    let (target_host, target_port) = match atyp {
        0x01 => {
            let ip = std::net::Ipv4Addr::new(buf[4], buf[5], buf[6], buf[7]);
            let port = u16::from_be_bytes([buf[8], buf[9]]);
            (ip.to_string(), port)
        },
        0x03 => {
            let dlen = buf[4] as usize;
            let domain = String::from_utf8_lossy(&buf[5..5+dlen]).to_string();
            let port = u16::from_be_bytes([buf[5+dlen], buf[6+dlen]]);
            (domain, port)
        },
        _ => {
            client.write_all(&[0x05, 0x08, 0x00, 0x01, 0,0,0,0, 0,0]).await?;
            return Ok(());
        }
    };

    let target_addr = format!("{}:{}", target_host, target_port);
    match TcpStream::connect(&target_addr).await {
        Ok(mut upstream) => {
            client.write_all(&[0x05, 0x00, 0x00, 0x01, 0,0,0,0, 0,0]).await?;
            tokio::io::copy_bidirectional(&mut client, &mut upstream).await?;
        },
        Err(_) => {
            client.write_all(&[0x05, 0x05, 0x00, 0x01, 0,0,0,0, 0,0]).await?;
        }
    }
    Ok(())
}
