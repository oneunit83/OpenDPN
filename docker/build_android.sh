#!/bin/bash
set -e
cd /app

echo "[Docker] Building OpenDPN Android..."

# Rust Android libraries
cd rust_core
cargo ndk -t arm64-v8a -o ../flutter_app/android/app/src/main/jniLibs build --release
cargo ndk -t armeabi-v7a -o ../flutter_app/android/app/src/main/jniLibs build --release
cargo ndk -t x86_64 -o ../flutter_app/android/app/src/main/jniLibs build --release

# Flutter
cd ../flutter_app
flutter gen-l10n
flutter build apk --release
flutter build appbundle --release

# Package
mkdir -p /app/build/docker-android
cp build/app/outputs/flutter-apk/app-release.apk /app/build/docker-android/opendpn-android.apk
cp build/app/outputs/bundle/release/app-release.aab /app/build/docker-android/opendpn-android.aab

echo "[Docker] Done: build/docker-android/"
