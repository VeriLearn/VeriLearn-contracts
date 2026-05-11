#!/usr/bin/env bash
set -euo pipefail

NETWORK="${NETWORK:-local}"
E2E_DIR="e2e-tests"

echo "==> VeriLearn-contracts: Running E2E tests (network: ${NETWORK})"

# Build contracts
echo "==> Building contracts..."
./scripts/build.sh

# Start local network if needed
if [[ "$NETWORK" == "local" ]]; then
    echo "==> Starting local Soroban network..."
    stellar network start local &
    NETWORK_PID=$!
    sleep 5
    trap 'echo "==> Stopping local network..."; kill $NETWORK_PID 2>/dev/null || true' EXIT
fi

# Deploy contracts
echo "==> Deploying contracts..."
for wasm in target/wasm32-unknown-unknown/release/*.wasm; do
    name=$(basename "$wasm" .wasm | tr '_' '-')
    STELLAR_SECRET_KEY="${STELLAR_SECRET_KEY:-}" \
        ./scripts/deploy.sh --network "$NETWORK" --contract "$name" --wasm "$wasm" || true
done

# Run E2E tests
echo "==> Running E2E test suite..."
cd "$E2E_DIR"
npm ci --silent
npm test

echo ""
echo "✅ E2E tests complete."
