#!/bin/bash
set -e
cd /app/rust
cargo ndk -t armeabi-v7a -t arm64-v8a -t x86_64 -o ../flutter/android/app/src/main/jniLibs build --release
cd /app/flutter
flutter pub get
flutter build apk --release
flutter build appbundle --release
mkdir -p /app/build/docker-android
cp build/app/outputs/flutter-apk/app-release.apk /app/build/docker-android/opendpn-android.apk
cp build/app/outputs/bundle/release/app-release.aab /app/build/docker-android/opendpn-android.aab
