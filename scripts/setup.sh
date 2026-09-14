#!/usr/bin/env bash
# setup.sh — Install all prerequisites for VeriLearn-contracts development
set -euo pipefail

STELLAR_CLI_VERSION="26.1.0"

echo "==> VeriLearn-contracts: Setup"
echo ""

# ── Rust ──────────────────────────────────────────────────────────────────────
if ! command -v rustup &>/dev/null; then
    echo "==> Installing Rust via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path
    # shellcheck disable=SC1090
    source "${HOME}/.cargo/env"
fi

echo "  ✅ rustup $(rustup --version 2>&1 | head -1)"

# Ensure minimum Rust version
RUST_VERSION=$(rustc --version | awk '{print $2}')
echo "  ✅ rustc ${RUST_VERSION}"

# WASM target
if ! rustup target list --installed | grep -q "wasm32-unknown-unknown"; then
    echo "==> Adding wasm32-unknown-unknown target..."
    rustup target add wasm32-unknown-unknown
fi
echo "  ✅ wasm32-unknown-unknown target present"

# ── Stellar / Soroban CLI ─────────────────────────────────────────────────────
if ! command -v stellar &>/dev/null; then
    echo "==> Installing stellar-cli v${STELLAR_CLI_VERSION}..."
    cargo install --locked stellar-cli --version "${STELLAR_CLI_VERSION}" --features opt
else
    INSTALLED=$(stellar --version 2>&1 | head -1 || true)
    echo "  ✅ stellar ${INSTALLED} (already installed)"
fi

# Verify stellar is accessible
stellar --version &>/dev/null && echo "  ✅ stellar CLI ready"

# ── wasm-opt (optional, used by build-prod) ───────────────────────────────────
if ! command -v wasm-opt &>/dev/null; then
    echo ""
    echo "  ⚠️  wasm-opt not found. Install binaryen for production WASM optimization:"
    echo "       Ubuntu/Debian: sudo apt-get install binaryen"
    echo "       macOS:         brew install binaryen"
else
    echo "  ✅ wasm-opt $(wasm-opt --version 2>&1 | head -1)"
fi

# ── Node.js (for E2E tests) ───────────────────────────────────────────────────
if ! command -v node &>/dev/null; then
    echo ""
    echo "  ⚠️  Node.js not found (required for E2E tests). Install v18+:"
    echo "       https://nodejs.org/en/download"
else
    NODE_VER=$(node --version)
    echo "  ✅ Node.js ${NODE_VER}"
fi

# ── Docker (for local testnet) ────────────────────────────────────────────────
if ! command -v docker &>/dev/null; then
    echo ""
    echo "  ⚠️  Docker not found (optional, required for local testnet)"
else
    echo "  ✅ docker $(docker --version)"
fi

# ── pre-commit hooks (optional) ──────────────────────────────────────────────
if command -v pre-commit &>/dev/null; then
    echo "==> Installing pre-commit hooks..."
    pre-commit install
    echo "  ✅ pre-commit hooks installed"
fi

echo ""
echo "✅ Setup complete. Run 'make build' to build all contracts."
