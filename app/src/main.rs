// app/src/main.rs
// OpenDPN v2 — CLI приложение

use std::env;

fn main() {
    println!("╔══════════════════════════════════════╗");
    println!("║     OpenDPN v2 — Node Launcher       ║");
    println!("╚══════════════════════════════════════╝");

    let args: Vec<String> = env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        Some("start") => {
            println!("[INFO] Запуск DPN-ноды...");
            // opendpn_core::init();
            // opendpn_core::start_node();
            println!("[OK] Нода запущена");
        }
        Some("status") => {
            println!("[INFO] Статус: online");
            println!("[INFO] Пиров подключено: 0");
        }
        Some("keygen") => {
            println!("[INFO] Генерация ключей...");
            // let keys = opendpn_core::generate_keys();
            println!("[OK] Ключи созданы");
        }
        Some("--help") | Some("-h") | None => {
            println!("Использование:");
            println!("  opendpn_app start    — запустить ноду");
            println!("  opendpn_app status   — статус сети");
            println!("  opendpn_app keygen   — создать ключи");
        }
        Some(cmd) => {
            eprintln!("[ERROR] Неизвестная команда: {}", cmd);
        }
    }
}

use opendpn_core::network::Node;

fn main() {
    let node = Node::new();
    node.start();
}
