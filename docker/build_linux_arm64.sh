#!/bin/bash
set -e
cd /app/rust
cargo build --release --target aarch64-unknown-linux-gnu
cd /app/flutter
flutter pub get
flutter build linux --release
mkdir -p /app/build/arm64
cp /app/rust/target/aarch64-unknown-linux-gnu/release/libopendpn_core.so /app/build/arm64/
cd build/linux/arm64/release/bundle
tar czf /app/build/opendpn-linux-arm64.tar.gz .
