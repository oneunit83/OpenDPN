#!/bin/bash
# OpenDPN Docker Build Orchestrator for Garuda Linux
# Usage: ./build_docker.sh [all|linux|android|arm64|clean]

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
BUILD_DIR="$PROJECT_DIR/build"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

info() { echo -e "${GREEN}[DOCKER]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
error() { echo -e "${RED}[ERROR]${NC} $1"; }
step() { echo -e "${BLUE}[STEP]${NC} $1"; }

TARGET="${1:-all}"
mkdir -p "$BUILD_DIR"

# ─── Check Docker ───
if ! command -v docker &> /dev/null; then
    error "Docker not found!"
    info "Install on Garuda: sudo pacman -S docker"
    info "Then: sudo systemctl enable --now docker"
    info "And: sudo usermod -aG docker $USER (logout & login)"
    exit 1
fi

# ─── Check Docker Buildx ───
if ! docker buildx version &> /dev/null; then
    warn "Docker Buildx not found. Installing..."
    sudo pacman -S --needed --noconfirm docker-buildx
fi

# ─── Create buildx builder for multi-platform ───
BUILDER_NAME="opendpn-builder"
if ! docker buildx inspect "$BUILDER_NAME" &> /dev/null; then
    step "Creating multi-platform Docker builder..."
    docker buildx create --name "$BUILDER_NAME" --driver docker-container --bootstrap --use
else
    docker buildx use "$BUILDER_NAME"
fi

# ─── Enable QEMU for ARM emulation ───
step "Enabling QEMU for ARM64 emulation..."
docker run --rm --privileged multiarch/qemu-user-static --reset -p yes || true

cd "$PROJECT_DIR"

build_linux() {
    step "Building Linux x86_64 Desktop..."
    docker build -f docker/Dockerfile.flutter-linux -t opendpn-linux .
    docker run --rm -v "$PROJECT_DIR:/app" -w /app opendpn-linux ./docker/build_linux.sh
    info "Done: build/opendpn-linux-x64.tar.gz"
}

build_android() {
    step "Building Android (arm64-v8a, armeabi-v7a, x86_64)..."
    docker build -f docker/Dockerfile.flutter-android -t opendpn-android .
    docker run --rm -v "$PROJECT_DIR:/app" -w /app opendpn-android ./docker/build_android.sh
    info "Done: build/docker-android/"
}

build_arm64() {
    step "Building Linux ARM64 (via QEMU)..."
    # Build ARM64 image with QEMU
    docker buildx build --platform linux/arm64         -f docker/Dockerfile.rust-arm64         -t opendpn-rust-arm64         --load         .

    mkdir -p "$BUILD_DIR/arm64"
    docker run --rm -v "$BUILD_DIR/arm64:/out" opendpn-rust-arm64

    info "Done: build/arm64/libopendpn_core.so"

    # Full ARM64 bundle (optional, slow)
    read -p "Build full Flutter ARM64 bundle? (takes 10-15 min) [y/N] " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        step "Building full Linux ARM64 bundle (slow)..."
        docker buildx build --platform linux/arm64             -f docker/Dockerfile.flutter-linux-arm64             -t opendpn-linux-arm64             --load             .
        docker run --rm -v "$BUILD_DIR:/out" opendpn-linux-arm64
        info "Done: build/opendpn-linux-arm64.tar.gz"
    fi
}

clean() {
    step "Cleaning Docker images and build cache..."
    docker rmi opendpn-linux opendpn-android opendpn-rust-arm64 opendpn-linux-arm64 2>/dev/null || true
    docker buildx prune -f
    rm -rf "$BUILD_DIR"/*
    info "Cleaned!"
}

# ─── Main ───
case "$TARGET" in
    linux)
        build_linux
        ;;
    android)
        build_android
        ;;
    arm64)
        build_arm64
        ;;
    clean)
        clean
        ;;
    all|*)
        step "Building ALL targets..."
        build_linux
        build_android
        build_arm64
        ;;
esac

echo ""
echo "=========================================="
echo -e "${GREEN}  DOCKER BUILD COMPLETE!${NC}"
echo "=========================================="
echo ""
echo "Artifacts in: $BUILD_DIR"
ls -lh "$BUILD_DIR"/*.tar.gz "$BUILD_DIR"/*.apk "$BUILD_DIR"/*.aab 2>/dev/null || true
ls -lh "$BUILD_DIR"/*/* 2>/dev/null || true
echo ""
