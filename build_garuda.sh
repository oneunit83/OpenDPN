#!/bin/bash
# OpenDPN Full Build Script for Garuda Linux
# Builds: Linux, Android, Windows (cross), Web
# Usage: ./build_garuda.sh [clean]

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
BUILD_DIR="$PROJECT_DIR/build"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

info() { echo -e "${GREEN}[BUILD]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
error() { echo -e "${RED}[ERROR]${NC} $1"; }
step() { echo -e "${BLUE}[STEP]${NC} $1"; }

mkdir -p "$BUILD_DIR"

# ─── Clean if requested ───
if [ "$1" == "clean" ]; then
    info "Cleaning build directory..."
    rm -rf "$BUILD_DIR"/*
fi

# ═══════════════════════════════════════════
# STEP 1: RUST CORE
# ═══════════════════════════════════════════
step "Building Rust Core..."
cd "$PROJECT_DIR/rust_core"

# Linux x86_64
info "  → Linux x86_64"
cargo build --release
mkdir -p "$BUILD_DIR/linux"
cp target/release/libopendpn_core.so "$BUILD_DIR/linux/"
cp target/release/libopendpn_core.so "$PROJECT_DIR/flutter_app/linux/"

# Android (arm64, armv7, x86_64)
if command -v cargo-ndk &> /dev/null && [ -n "$ANDROID_HOME" ]; then
    info "  → Android (arm64-v8a, armeabi-v7a, x86_64)"
    cargo ndk -t arm64-v8a -o "$PROJECT_DIR/flutter_app/android/app/src/main/jniLibs" build --release
    cargo ndk -t armeabi-v7a -o "$PROJECT_DIR/flutter_app/android/app/src/main/jniLibs" build --release
    cargo ndk -t x86_64 -o "$PROJECT_DIR/flutter_app/android/app/src/main/jniLibs" build --release
    mkdir -p "$BUILD_DIR/android"
    cp -r "$PROJECT_DIR/flutter_app/android/app/src/main/jniLibs" "$BUILD_DIR/android/"
else
    warn "  → Android skipped (cargo-ndk or ANDROID_HOME missing)"
fi

# Windows (cross via mingw)
if command -v x86_64-w64-mingw32-gcc &> /dev/null; then
    info "  → Windows x86_64 (cross-compile)"
    rustup target add x86_64-pc-windows-gnu 2>/dev/null || true
    cargo build --release --target x86_64-pc-windows-gnu
    mkdir -p "$BUILD_DIR/windows"
    cp "target/x86_64-pc-windows-gnu/release/opendpn_core.dll" "$BUILD_DIR/windows/" 2>/dev/null || true
    cp "target/x86_64-pc-windows-gnu/release/opendpn_core.dll" "$PROJECT_DIR/flutter_app/windows/" 2>/dev/null || true
else
    warn "  → Windows skipped (mingw-w64-gcc missing)"
fi

# ═══════════════════════════════════════════
# STEP 2: FLUTTER GUI
# ═══════════════════════════════════════════
step "Building Flutter App..."
cd "$PROJECT_DIR/flutter_app"

# Generate localizations
info "  → Generating localizations"
flutter gen-l10n

# Linux Desktop
info "  → Linux Desktop"
flutter build linux --release
mkdir -p "$BUILD_DIR/flutter-linux"
cp -r build/linux/x64/release/bundle/* "$BUILD_DIR/flutter-linux/"

# Android APK + AAB
if [ -d "$PROJECT_DIR/flutter_app/android/app/src/main/jniLibs/arm64-v8a" ]; then
    info "  → Android APK"
    flutter build apk --release
    mkdir -p "$BUILD_DIR/flutter-android"
    cp build/app/outputs/flutter-apk/app-release.apk "$BUILD_DIR/flutter-android/opendpn-android.apk"

    info "  → Android App Bundle"
    flutter build appbundle --release
    cp build/app/outputs/bundle/release/app-release.aab "$BUILD_DIR/flutter-android/opendpn-android.aab"
else
    warn "  → Android skipped (native libs missing)"
fi

# ═══════════════════════════════════════════
# STEP 3: PACKAGE
# ═══════════════════════════════════════════
step "Packaging artifacts..."
cd "$BUILD_DIR"

# Linux tarball
if [ -d "flutter-linux" ]; then
    tar czf "opendpn-linux-x64.tar.gz" -C flutter-linux .
    info "  → opendpn-linux-x64.tar.gz"
fi

# Android zip
if [ -d "flutter-android" ]; then
    cd flutter-android
    zip -r "../opendpn-android.zip" .
    cd ..
    info "  → opendpn-android.zip"
fi

# Windows zip (just the DLL for now)
if [ -f "windows/opendpn_core.dll" ]; then
    zip -j "opendpn-windows-dll.zip" windows/opendpn_core.dll
    info "  → opendpn-windows-dll.zip"
fi

# ═══════════════════════════════════════════
# DONE
# ═══════════════════════════════════════════
echo ""
echo "=========================================="
echo -e "${GREEN}  BUILD COMPLETE!${NC}"
echo "=========================================="
echo ""
echo "Artifacts in: $BUILD_DIR"
ls -lh "$BUILD_DIR"/*.tar.gz "$BUILD_DIR"/*.zip 2>/dev/null || true
echo ""
echo "To install locally:"
echo "  cd $BUILD_DIR/flutter-linux"
echo "  ./opendpn"
echo ""
