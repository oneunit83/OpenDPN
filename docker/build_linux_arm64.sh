#!/bin/bash
set -e
cd /app

echo "[Docker] Building OpenDPN Linux ARM64..."

# Rust ARM64
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
cd rust_core
cargo build --release --target aarch64-unknown-linux-gnu
cp target/aarch64-unknown-linux-gnu/release/libopendpn_core.so ../flutter_app/linux/

# Flutter
cd ../flutter_app
flutter gen-l10n
flutter build linux --release

# Package
mkdir -p /app/build/docker-linux-arm64
cp -r build/linux/arm64/release/bundle/* /app/build/docker-linux-arm64/ 2>/dev/null || cp -r build/linux/x64/release/bundle/* /app/build/docker-linux-arm64/
tar czf /app/build/opendpn-linux-arm64.tar.gz -C /app/build/docker-linux-arm64 .

echo "[Docker] Done: build/opendpn-linux-arm64.tar.gz"
