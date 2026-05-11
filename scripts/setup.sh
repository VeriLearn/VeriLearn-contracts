#!/usr/bin/env bash
set -euo pipefail

SOROBAN_VERSION="21.5.0"
STELLAR_VERSION="21.5.0"

echo "==> VeriLearn-contracts: Setting up development environment"

# Rust WASM target
echo "==> Installing Rust wasm32 target..."
rustup target add wasm32-unknown-unknown

# Soroban CLI
if ! command -v soroban &>/dev/null || [[ "$(soroban --version 2>&1 | awk '{print $2}')" != "$SOROBAN_VERSION" ]]; then
    echo "==> Installing Soroban CLI v${SOROBAN_VERSION}..."
    cargo install --locked soroban-cli --version "$SOROBAN_VERSION"
fi

# Stellar CLI
if ! command -v stellar &>/dev/null || [[ "$(stellar --version 2>&1 | awk '{print $2}')" != "$STELLAR_VERSION" ]]; then
    echo "==> Installing Stellar CLI v${STELLAR_VERSION}..."
    cargo install --locked stellar-cli --version "$STELLAR_VERSION"
fi

# Optional: Binaryen (wasm-opt)
if ! command -v wasm-opt &>/dev/null; then
    read -rp "Install Binaryen (wasm-opt) for WASM optimization? [y/N] " ans
    if [[ "$ans" =~ ^[Yy]$ ]]; then
        if command -v apt-get &>/dev/null; then
            sudo apt-get install -y binaryen
        elif command -v brew &>/dev/null; then
            brew install binaryen
        else
            echo "Please install Binaryen manually: https://github.com/WebAssembly/binaryen"
        fi
    fi
fi

echo ""
echo "==> Verifying installations..."
rustup target list --installed | grep wasm32-unknown-unknown
soroban --version
stellar --version

echo ""
echo "✅ Setup complete! Run './scripts/build.sh' to build all contracts."
