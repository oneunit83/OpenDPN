#!/usr/bin/env bash
set -euo pipefail

# CI Build Helper for OpenDPN
# Usage: ./scripts/ci-build.sh <target>
# Targets: linux-x64, linux-arm64, android, windows-x64

TARGET="${1:-linux-x64}"
PLATFORM=""
DOCKERFILE=""
OUTPUT_DIR="build"

case "$TARGET" in
  linux-x64)
    PLATFORM="linux/amd64"
    DOCKERFILE="Dockerfile.flutter-linux"
    ;;
  linux-arm64)
    PLATFORM="linux/arm64"
    DOCKERFILE="Dockerfile.flutter-linux-arm64"
    ;;
  android)
    PLATFORM="linux/amd64"
    DOCKERFILE="Dockerfile.flutter-android"
    ;;
  windows-x64)
    PLATFORM="linux/amd64"
    DOCKERFILE="Dockerfile.windows"
    ;;
  *)
    echo "Unknown target: $TARGET"
    echo "Usage: $0 {linux-x64|linux-arm64|android|windows-x64}"
    exit 1
    ;;
esac

echo "═══════════════════════════════════════════════════════════════"
echo "  Building OpenDPN for: $TARGET"
echo "  Platform: $PLATFORM"
echo "  Dockerfile: docker/$DOCKERFILE"
echo "═══════════════════════════════════════════════════════════════"

# Ensure buildx is available
docker buildx inspect opendpn-builder >/dev/null 2>&1 ||   docker buildx create --name opendpn-builder --use --bootstrap

# Build
docker buildx build \
  --platform "$PLATFORM" \
  --file "docker/$DOCKERFILE" \
  --tag "opendpn:$TARGET" \
  --output "type=local,dest=$OUTPUT_DIR" \
  .

echo ""
echo "✅ Build complete for $TARGET"
echo "📦 Output: $OUTPUT_DIR/"
find "$OUTPUT_DIR" -type f | head -20
