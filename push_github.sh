#!/bin/bash
# Push OpenDPN to GitHub and create Release
# Usage: ./push_github.sh YOUR_GITHUB_USERNAME [TAG]

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
GITHUB_USER="${1:-}"
TAG="${2:-v0.1.0}"
REPO_NAME="opendpn"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

info() { echo -e "${GREEN}[PUSH]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
error() { echo -e "${RED}[ERR]${NC} $1"; }
step() { echo -e "${BLUE}[STEP]${NC} $1"; }

if [ -z "$GITHUB_USER" ]; then
    error "Usage: $0 YOUR_GITHUB_USERNAME [TAG]"
    error "Example: $0 myname v0.1.0"
    exit 1
fi

# Check gh CLI
if ! command -v gh &> /dev/null; then
    info "Installing GitHub CLI..."
    sudo pacman -S --needed --noconfirm github-cli || {
        error "Failed to install gh. Install manually:"
        error "  sudo pacman -S github-cli"
        exit 1
    }
fi

# Check auth
if ! gh auth status &> /dev/null; then
    info "GitHub CLI not authenticated."
    info "Running: gh auth login"
    gh auth login
fi

cd "$PROJECT_DIR"

# ═══════════════════════════════════════════
# STEP 1: Init git if needed
# ═══════════════════════════════════════════
if [ ! -d ".git" ]; then
    step "Initializing git repository..."
    git init
    git branch -M main
fi

# ═══════════════════════════════════════════
# STEP 2: Add remote
# ═══════════════════════════════════════════
REMOTE_URL="https://github.com/${GITHUB_USER}/${REPO_NAME}.git"
if ! git remote get-url origin &> /dev/null; then
    step "Adding remote: $REMOTE_URL"
    git remote add origin "$REMOTE_URL"
else
    info "Remote 'origin' already exists"
fi

# ═══════════════════════════════════════════
# STEP 3: Commit
# ═══════════════════════════════════════════
step "Committing all files..."
git add -A
git commit -m "release: OpenDPN ${TAG}

- Tor/I2P/MTProto/P2P protocol support
- SOCKS5 proxy server
- DoH/DoT DNS resolver
- Blockchain identity (ED25519)
- Post-Quantum KEM placeholder
- Flutter GUI with i18n (EN/RU/ZH)
- Cross-platform: Linux, Android, Windows" || true

# ═══════════════════════════════════════════
# STEP 4: Push source
# ═══════════════════════════════════════════
step "Pushing source code to GitHub..."
git push -u origin main || {
    warn "Push failed. If repo doesn't exist, create it first:"
    warn "  gh repo create ${REPO_NAME} --public --source=. --remote=origin --push"
    read -p "Create repo now? (y/n) " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        gh repo create "${REPO_NAME}" --public --source=. --remote=origin --push
    else
        exit 1
    fi
}

# ═══════════════════════════════════════════
# STEP 5: Build artifacts
# ═══════════════════════════════════════════
step "Building release artifacts..."
if [ -f "$SCRIPT_DIR/build_garuda.sh" ]; then
    "$SCRIPT_DIR/build_garuda.sh"
else
    warn "build_garuda.sh not found. Skipping artifact build."
fi

# ═══════════════════════════════════════════
# STEP 6: Create GitHub Release
# ═══════════════════════════════════════════
BUILD_DIR="$PROJECT_DIR/build"
if [ -d "$BUILD_DIR" ]; then
    step "Creating GitHub Release ${TAG}..."

    # Collect artifacts
    FILES=""
    for f in "$BUILD_DIR"/*.tar.gz "$BUILD_DIR"/*.zip; do
        [ -f "$f" ] && FILES="$FILES$f "
    done

    if [ -n "$FILES" ]; then
        gh release create "$TAG" \
            --title "OpenDPN ${TAG}" \
            --notes "OpenDPN Decentralized Privacy Network

## What's Included
- **Linux x64**: Desktop bundle with Flutter GUI
- **Android**: APK + App Bundle (arm64, armv7, x86_64)
- **Windows**: Cross-compiled DLL
- **Source**: Full Rust + Flutter source code

## Protocols
- Tor (SOCKS5)
- I2P (SAM API)
- MTProto Proxy
- P2P DHT Overlay
- DoH/DoT DNS
- Blockchain Identity
- Post-Quantum KEM

## Install
### Linux
\`\`\`bash
tar xzf opendpn-linux-x64.tar.gz
./opendpn
\`\`\`

### Android
Install \`opendpn-android.apk\` or use \`.aab\` for Play Store.

## Build from Source
See [README.md](README.md) for build instructions." \
            $FILES

        info "Release created: https://github.com/${GITHUB_USER}/${REPO_NAME}/releases/tag/${TAG}"
    else
        warn "No build artifacts found. Creating release without files..."
        gh release create "$TAG" \
            --title "OpenDPN ${TAG}" \
            --notes "Source code release. See README for build instructions."
    fi
else
    warn "Build directory not found. Skipping artifact upload."
    gh release create "$TAG" \
        --title "OpenDPN ${TAG}" \
        --notes "Source code release."
fi

# ═══════════════════════════════════════════
# STEP 7: Verify
# ═══════════════════════════════════════════
echo ""
echo "=========================================="
echo -e "${GREEN}  ALL DONE!${NC}"
echo "=========================================="
echo ""
echo "Repository:  https://github.com/${GITHUB_USER}/${REPO_NAME}"
echo "Release:     https://github.com/${GITHUB_USER}/${REPO_NAME}/releases/tag/${TAG}"
echo ""
echo "Next steps:"
echo "  - GitHub Actions will auto-build on next push"
echo "  - Enable GitHub Pages for documentation"
echo "  - Share the release link!"
echo ""
