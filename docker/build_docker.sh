#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
TARGET="${1:-all}"

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'; BLUE='\033[0;34m'; NC='\033[0m'
log()  { echo -e "${GREEN}[STEP]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
err()  { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }
info() { echo -e "${BLUE}[INFO]${NC} $1"; }

[[ "$(command -v docker)" ]] || err "Docker не установлен: sudo pacman -S docker docker-buildx"

# Проверка: Flutter скачан на хост?
if [ ! -d "$PROJECT_ROOT/flutter" ]; then
    err "Flutter SDK не найден в $PROJECT_ROOT/flutter/\nСкачайте: curl -L -o flutter.tar.xz https://storage.googleapis.com/flutter_infra_release/releases/stable/linux/flutter_linux_3.24.0-stable.tar.xz && tar xf flutter.tar.xz"
fi

setup_qemu() {
    log "Enabling QEMU for ARM64..."
    docker run --rm --privileged multiarch/qemu-user-static --reset -p yes 2>/dev/null || true
}

setup_buildx() {
    if ! docker buildx inspect opendpn-builder &>/dev/null; then
        log "Creating buildx builder..."
        docker buildx create --name opendpn-builder --driver docker-container --bootstrap --use
    else
        docker buildx use opendpn-builder
    fi
}

build_linux() {
    log "Building Linux x86_64..."
    docker buildx build --platform linux/amd64         --file "$SCRIPT_DIR/Dockerfile.flutter-linux"         --tag opendpn:linux-x64         --output type=local,dest="$PROJECT_ROOT/build"         "$PROJECT_ROOT"
    log "Done: build/opendpn-linux-x64.tar.gz"
}

build_android() {
    log "Building Android..."
    docker buildx build --platform linux/amd64         --file "$SCRIPT_DIR/Dockerfile.flutter-android"         --tag opendpn:android         --output type=local,dest="$PROJECT_ROOT/build"         "$PROJECT_ROOT"
    log "Done: build/docker-android/*.apk *.aab"
}

build_arm64() {
    setup_qemu
    log "Building Linux ARM64 (QEMU, ~15-25 min)..."
    docker buildx build --platform linux/arm64         --file "$SCRIPT_DIR/Dockerfile.flutter-linux-arm64"         --tag opendpn:linux-arm64         --output type=local,dest="$PROJECT_ROOT/build"         "$PROJECT_ROOT"
    log "Done: build/opendpn-linux-arm64.tar.gz"
}

case "$TARGET" in
    linux)   build_linux ;;
    android) build_android ;;
    arm64)   build_arm64 ;;
    all)
        setup_buildx
        build_linux
        build_android
        build_arm64
        log ""
        log "═══════════════════════════════════════════════════════"
        log "  ВСЕ СБОРКИ ЗАВЕРШЕНЫ!"
        log "═══════════════════════════════════════════════════════"
        info "  build/opendpn-linux-x64.tar.gz"
        info "  build/opendpn-linux-arm64.tar.gz"
        info "  build/docker-android/opendpn-android.apk"
        info "  build/docker-android/opendpn-android.aab"
        log "═══════════════════════════════════════════════════════"
        ;;
    *)
        echo "Usage: $0 {linux|android|arm64|all}"
        echo ""
        echo "Targets:"
        echo "  linux   — Linux x86_64 desktop (2-3 мин)"
        echo "  android — Android APK + AAB (5-7 мин)"
        echo "  arm64   — Linux ARM64 via QEMU (15-25 мин)"
        echo "  all     — Все платформы (30-40 мин)"
        exit 1
        ;;
esac
