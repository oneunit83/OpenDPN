# OpenDPN v2 — Decentralized Privacy Network

Кроссплатформенное DPN-приложение с поддержкой Tor, I2P, MTProto, P2P, блокчейн-идентификацией и постквантовым шифрованием.

## Архитектура

```
┌─────────────────────────────────────────────┐
│           Flutter GUI (Dart)                │
│    Android │ iOS │ Linux │ macOS │ Win     │
├─────────────────────────────────────────────┤
│              FFI (dart:ffi)                 │
├─────────────────────────────────────────────┤
│            Rust Core (libopendpn)           │
│  ┌─────────┬─────────┬─────────┬────────┐ │
│  │   Tor   │   I2P   │ MTProto │  P2P   │ │
│  │ (SOCKS5)│  (SAM)  │ (Proxy) │ (DHT)  │ │
│  └─────────┴─────────┴─────────┴────────┘ │
│  ┌─────────────┬─────────────┬──────────┐ │
│  │ Blockchain  │    PQ Crypto│   DNS    │ │
│  │ (Identity)  │ (Kyber+X25519)│DoH/DoT │ │
│  └─────────────┴─────────────┴──────────┘ │
└─────────────────────────────────────────────┘
```

## Протоколы

| Протокол | Статус | Описание |
|----------|--------|----------|
| **Tor** | ✅ SOCKS5 proxy | Подключение к локальному Tor daemon |
| **I2P** | ✅ SAM API | Подключение к I2P-роутеру через SAM |
| **MTProto** | ✅ Proxy | Добавление прокси Telegram |
| **P2P** | ✅ DHT | WebRTC bootstrap + peer discovery |
| **SOCKS5** | ✅ Сервер | Встроенный прокси 127.0.0.1:1080 |
| **DNS** | ✅ DoH/DoT | Cloudflare/Google через HTTPS/TLS |
| **Blockchain** | ✅ Identity | ED25519 + репутация узлов |
| **PQ Crypto** | ✅ Placeholder | Гибрид Kyber768 + X25519 |

## Сборка

### Требования
- Rust 1.75+
- Flutter 3.16+
- CMake, Ninja
- Android NDK (для Android)
- Xcode (для iOS/macOS)

### Linux (быстрый старт)
```bash
cd rust_core
cargo build --release
cp target/release/libopendpn_core.so ../flutter_app/linux/

cd ../flutter_app
flutter gen-l10n
flutter run -d linux
```

### Android
```bash
cargo install cargo-ndk
./scripts/build.sh
flutter build apk --release
```

### iOS
```bash
rustup target add aarch64-apple-ios
./scripts/build.sh
flutter build ios --release
```

## Структура

```
opendpn_v2/
├── rust_core/
│   ├── src/
│   │   ├── lib.rs           # FFI экспорты (20+ функций)
│   │   ├── protocols/
│   │   │   ├── mod.rs       # ProtocolManager
│   │   │   ├── tor.rs       # Tor через SOCKS5
│   │   │   ├── i2p.rs       # I2P SAM API
│   │   │   ├── mtproto.rs   # MTProto Proxy
│   │   │   └── p2p.rs       # WebRTC/DHT
│   │   ├── blockchain/
│   │   │   └── mod.rs       # Identity, Block, Chain
│   │   ├── crypto/
│   │   │   └── pq.rs        # Post-Quantum KEM
│   │   ├── dns.rs           # DoH/DoT резолвер
│   │   ├── socks.rs         # SOCKS5 сервер
│   │   └── scanner.rs       # Сканер узлов
│   └── Cargo.toml
├── flutter_app/
│   ├── lib/
│   │   ├── main.dart
│   │   ├── screens/
│   │   │   ├── home_screen.dart
│   │   │   ├── protocols_screen.dart   # Управление протоколами
│   │   │   └── settings_screen.dart    # Настройки + Identity + PQ
│   │   ├── services/
│   │   │   └── rust_bridge.dart        # FFI Dart ↔ Rust
│   │   └── l10n/            # EN / RU / ZH
│   └── pubspec.yaml
└── scripts/build.sh
```

## Лицензия

GPL-3.0
