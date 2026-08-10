#!/bin/bash
set -e
echo "========================================"
echo "  OpenDPN v2 Build Script"
echo "========================================"

cd rust_core

echo "[1/4] Building Rust core for Linux x86_64..."
cargo build --release
cp target/release/libopendpn_core.so ../flutter_app/linux/ 2>/dev/null || true

if command -v cargo-ndk &> /dev/null; then
    echo "[2/4] Building Android libraries..."
    cargo ndk -t arm64-v8a -o ../flutter_app/android/app/src/main/jniLibs build --release
    cargo ndk -t armeabi-v7a -o ../flutter_app/android/app/src/main/jniLibs build --release
    cargo ndk -t x86_64 -o ../flutter_app/android/app/src/main/jniLibs build --release
else
    echo "[!] cargo-ndk not found. Install: cargo install cargo-ndk"
fi

if [[ "$OSTYPE" == "darwin"* ]]; then
    echo "[3/4] Building macOS/iOS..."
    rustup target add aarch64-apple-ios x86_64-apple-darwin aarch64-apple-darwin 2>/dev/null || true
    cargo build --release --target x86_64-apple-darwin 2>/dev/null || true
    cargo build --release --target aarch64-apple-darwin 2>/dev/null || true
    cp target/release/libopendpn_core.dylib ../flutter_app/macos/ 2>/dev/null || true
fi

if command -v x86_64-w64-mingw32-gcc &> /dev/null; then
    echo "[4/4] Cross-compiling Windows..."
    rustup target add x86_64-pc-windows-gnu 2>/dev/null || true
    cargo build --release --target x86_64-pc-windows-gnu
    cp target/x86_64-pc-windows-gnu/release/opendpn_core.dll ../flutter_app/windows/ 2>/dev/null || true
fi

cd ../flutter_app
echo "[5/5] Generating Flutter localizations..."
flutter gen-l10n

echo ""
echo "========================================"
echo "  Build Complete!"
echo "========================================"
echo "Run: flutter run -d linux"
