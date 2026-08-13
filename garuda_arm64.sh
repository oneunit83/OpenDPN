# fast script garuda_arm64.sh


#!/bin/bash
cd ~/opendpn_v2

echo "=== Android ARM (arm64 + armv7) ==="
cd rust_core
cargo ndk -t arm64-v8a -t armeabi-v7a -o ../flutter_app/android/app/src/main/jniLibs build --release

echo "=== Linux ARM64 (cross) ==="
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
cargo build --release --target aarch64-unknown-linux-gnu
mkdir -p ../build/linux-arm64
cp target/aarch64-unknown-linux-gnu/release/libopendpn_core.so ../build/linux-arm64/

echo "=== Linux x86_64 (native) ==="
cargo build --release
cp target/release/libopendpn_core.so ../flutter_app/linux/

echo "=== Flutter Android (universal APK) ==="
cd ../flutter_app
flutter gen-l10n
flutter build apk --release

echo "Done!"
ls -lh ../build/linux-arm64/
ls -lh build/app/outputs/flutter-apk/
