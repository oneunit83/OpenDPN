#!/bin/bash
set -e
cd /app

echo "[Docker] Building OpenDPN Linux x86_64..."

# Rust
cd rust_core
cargo build --release
cp target/release/libopendpn_core.so ../flutter_app/linux/

# Flutter
cd ../flutter_app
flutter gen-l10n
flutter build linux --release

# Package
mkdir -p /app/build/docker-linux
cp -r build/linux/x64/release/bundle/* /app/build/docker-linux/
tar czf /app/build/opendpn-linux-x64.tar.gz -C /app/build/docker-linux .

echo "[Docker] Done: build/opendpn-linux-x64.tar.gz"
