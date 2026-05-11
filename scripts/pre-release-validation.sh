#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:?Usage: $0 <version>}"

echo "==> VeriLearn-contracts: Pre-release validation for ${VERSION}"
ERRORS=0

check() {
    local label="$1"; shift
    if "$@" &>/dev/null; then
        echo "  ✅ ${label}"
    else
        echo "  ❌ ${label}"
        ERRORS=$((ERRORS + 1))
    fi
}

echo ""
echo "--- Format & Lint ---"
check "cargo fmt"    cargo fmt --all -- --check
check "cargo clippy" cargo clippy --workspace --all-targets --all-features -- -D warnings -D nonstandard-style

echo ""
echo "--- Tests ---"
check "cargo test" cargo test --workspace

echo ""
echo "--- Build ---"
check "WASM build" cargo build --release --target wasm32-unknown-unknown --workspace

echo ""
echo "--- Version tag ---"
if git tag --list | grep -q "^${VERSION}$"; then
    echo "  ❌ Tag ${VERSION} already exists"
    ERRORS=$((ERRORS + 1))
else
    echo "  ✅ Tag ${VERSION} is available"
fi

echo ""
if [[ $ERRORS -eq 0 ]]; then
    echo "✅ All checks passed. Ready to release ${VERSION}."
else
    echo "❌ ${ERRORS} check(s) failed. Fix issues before releasing."
    exit 1
fi
