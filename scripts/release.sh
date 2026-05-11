#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:?Usage: $0 [-y] <version>}"
AUTO_CONFIRM=false

if [[ "$VERSION" == "-y" ]]; then
    AUTO_CONFIRM=true
    VERSION="${2:?Usage: $0 [-y] <version>}"
fi

echo "==> VeriLearn-contracts: Creating release ${VERSION}"

# Validate first
./scripts/pre-release-validation.sh "$VERSION"

if [[ "$AUTO_CONFIRM" == "false" ]]; then
    read -rp "Proceed with release ${VERSION}? [y/N] " ans
    [[ "$ans" =~ ^[Yy]$ ]] || { echo "Aborted."; exit 1; }
fi

# Build optimized artifacts
echo "==> Building release artifacts..."
OPTIMIZE=true ./scripts/build.sh

# Generate checksums
echo "==> Generating checksums..."
ARTIFACTS_DIR="target/release-artifacts/${VERSION}"
mkdir -p "$ARTIFACTS_DIR"
find target/wasm32-unknown-unknown/release -name "*.wasm" -exec cp {} "$ARTIFACTS_DIR/" \;
cd "$ARTIFACTS_DIR"
sha256sum ./*.wasm > checksums.sha256
cd - >/dev/null

# Tag and push
echo "==> Tagging release..."
git tag -a "$VERSION" -m "Release ${VERSION}"
git push origin "$VERSION"

echo ""
echo "✅ Release ${VERSION} complete."
echo "   Artifacts: ${ARTIFACTS_DIR}"
echo "   Checksums: ${ARTIFACTS_DIR}/checksums.sha256"
