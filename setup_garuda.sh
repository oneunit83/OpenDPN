#!/bin/bash
# OpenDPN Setup Script for Garuda Linux / Arch Linux
# Run: chmod +x setup_garuda.sh && ./setup_garuda.sh

set -e

echo "=========================================="
echo "  OpenDPN Setup for Garuda Linux"
echo "=========================================="
echo ""

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

info() { echo -e "${GREEN}[INFO]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
error() { echo -e "${RED}[ERROR]${NC} $1"; }

# ─── 1. System Update ───
info "Updating system packages..."
sudo pacman -Syu --noconfirm

# ─── 2. Base Development Tools ───
info "Installing base development tools..."
sudo pacman -S --needed --noconfirm \
    base-devel \
    git \
    cmake \
    ninja \
    clang \
    llvm \
    lld \
    pkgconf \
    gtk3 \
    libblkid \
    liblzma \
    curl \
    wget \
    unzip \
    zip \
    python \
    python-pip

# ─── 3. Rust (rustup) ───
if ! command -v rustup &> /dev/null; then
    info "Installing Rust via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
else
    info "Rust already installed, updating..."
    rustup update
fi

# Add targets
info "Adding Rust targets..."
rustup target add x86_64-unknown-linux-gnu
rustup target add aarch64-linux-android
rustup target add armv7-linux-androideabi
rustup target add x86_64-linux-android
rustup target add x86_64-pc-windows-gnu

# ─── 4. Android SDK / NDK ───
if ! command -v sdkmanager &> /dev/null; then
    warn "Android SDK not found. Installing command line tools..."

    ANDROID_DIR="$HOME/Android"
    mkdir -p "$ANDROID_DIR/cmdline-tools"

    cd /tmp
    wget -q https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip
    unzip -q commandlinetools-linux-*.zip
    mv cmdline-tools "$ANDROID_DIR/cmdline-tools/latest"
    rm commandlinetools-linux-*.zip

    export PATH="$ANDROID_DIR/cmdline-tools/latest/bin:$PATH"

    # Accept licenses and install
    yes | sdkmanager --licenses || true
    sdkmanager "platform-tools" "platforms;android-34" "build-tools;34.0.0" "ndk;26.1.10909125"

    # Add to shell
    if ! grep -q "ANDROID_HOME" "$HOME/.bashrc"; then
        echo '' >> "$HOME/.bashrc"
        echo '# Android SDK' >> "$HOME/.bashrc"
        echo 'export ANDROID_HOME=$HOME/Android' >> "$HOME/.bashrc"
        echo 'export PATH=$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH' >> "$HOME/.bashrc"
    fi

    export ANDROID_HOME="$HOME/Android"
    export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH"
else
    info "Android SDK found."
    export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android}"
fi

# ─── 5. cargo-ndk ───
if ! command -v cargo-ndk &> /dev/null; then
    info "Installing cargo-ndk..."
    cargo install cargo-ndk
else
    info "cargo-ndk already installed."
fi

# ─── 6. Flutter ───
if ! command -v flutter &> /dev/null; then
    info "Installing Flutter..."
    sudo pacman -S --needed --noconfirm flutter
    # Alternative: git clone method
    # git clone https://github.com/flutter/flutter.git -b stable $HOME/flutter
    # echo 'export PATH=$HOME/flutter/bin:$PATH' >> ~/.bashrc
else
    info "Flutter found, upgrading..."
    flutter upgrade
fi

# Doctor check
info "Running flutter doctor..."
flutter doctor

# ─── 7. Linux Desktop deps ───
info "Installing Linux desktop dependencies..."
sudo pacman -S --needed --noconfirm \
    lib32-gcc-libs \
    lib32-glibc \
    libepoxy

# ─── 8. MinGW for Windows cross-compile ───
info "Installing MinGW for Windows cross-compilation..."
sudo pacman -S --needed --noconfirm mingw-w64-gcc mingw-w64-binutils

# ─── 9. Optional: Docker for clean builds ───
if ! command -v docker &> /dev/null; then
    warn "Docker not found. Install if you want containerized builds:"
    warn "  sudo pacman -S docker"
fi

# ─── 10. Git config check ───
if [ -z "$(git config --global user.name)" ] || [ -z "$(git config --global user.email)" ]; then
    warn "Git user not configured!"
    warn "  git config --global user.name 'Your Name'"
    warn "  git config --global user.email 'your@email.com'"
fi

echo ""
echo "=========================================="
echo "  Setup Complete!"
echo "=========================================="
echo ""
echo "Next steps:"
echo "  1. source ~/.bashrc  (or restart terminal)"
echo "  2. cd opendpn_v2"
echo "  3. ./scripts/build_garuda.sh"
echo ""
echo "To push to GitHub:"
echo "  1. Create repo at https://github.com/new"
echo "  2. ./scripts/push_github.sh YOUR_USERNAME"
echo ""
