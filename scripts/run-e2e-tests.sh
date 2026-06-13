#!/usr/bin/env bash
# run-e2e-tests.sh — Build, deploy, and run the full E2E test suite against a
# local Soroban network. Tears down the network on exit.
set -euo pipefail

NETWORK="${NETWORK:-local}"
SOROBAN_RPC_URL="${SOROBAN_RPC_URL:-http://localhost:8000/soroban/rpc}"
NETWORK_READY_WAIT=15  # seconds to wait for the network to boot

CONTRACTS=(
    analytics
    token
    shared
    mobile-optimizer
    progress
    proxy
    search
    student-progress-tracker
)

cleanup() {
    echo ""
    echo "==> Stopping local Soroban network..."
    stellar network stop local 2>/dev/null || true
}

# ── Pre-flight checks ─────────────────────────────────────────────────────────
echo "==> VeriLearn E2E Tests (network: ${NETWORK})"
echo ""

for req in stellar node npm cargo; do
    if ! command -v "$req" &>/dev/null; then
        echo "❌ Required tool not found: ${req}"
        echo "   Run ./scripts/setup.sh first."
        exit 1
    fi
done

# ── Build all contracts ───────────────────────────────────────────────────────
echo "==> Building contracts..."
cargo build --release --target wasm32-unknown-unknown --workspace

# ── Start local network (skipped for non-local networks) ─────────────────────
if [[ "$NETWORK" == "local" ]]; then
    trap cleanup EXIT
    echo "==> Starting local Soroban network..."
    stellar network start local &
    echo "    Waiting ${NETWORK_READY_WAIT}s for network to start..."
    sleep "${NETWORK_READY_WAIT}"
fi

# ── Deploy all contracts ──────────────────────────────────────────────────────
if [[ -n "${STELLAR_SECRET_KEY:-}" ]]; then
    echo "==> Deploying contracts to ${NETWORK}..."
    mkdir -p target
    for contract in "${CONTRACTS[@]}"; do
        # Cargo normalises hyphens to underscores in WASM filenames
        wasm_name="${contract//-/_}"
        wasm_path="target/wasm32-unknown-unknown/release/${wasm_name}.wasm"
        if [[ -f "$wasm_path" ]]; then
            echo "    Deploying ${contract}..."
            CONTRACT_ID=$(stellar contract deploy \
                --wasm "$wasm_path" \
                --source "${STELLAR_SECRET_KEY}" \
                --rpc-url "${SOROBAN_RPC_URL}" \
                --network-passphrase "$(stellar network passphrase --network "${NETWORK}")" 2>/dev/null || true)
            if [[ -n "$CONTRACT_ID" ]]; then
                echo "$CONTRACT_ID" > "target/${contract}.${NETWORK}.id"
                echo "      → ${CONTRACT_ID}"
            fi
        else
            echo "    ⚠️  WASM not found for ${contract}: ${wasm_path}"
        fi
    done
else
    echo "  ℹ️  STELLAR_SECRET_KEY not set — skipping deployment, running tests against any existing IDs."
fi

# ── Install Node.js dependencies ──────────────────────────────────────────────
echo ""
echo "==> Installing E2E test dependencies..."
cd e2e-tests
npm install --silent

# ── Run Jest ──────────────────────────────────────────────────────────────────
echo ""
echo "==> Running E2E tests..."
NETWORK="${NETWORK}" SOROBAN_RPC_URL="${SOROBAN_RPC_URL}" npm run test:ci
cd ..

echo ""
echo "✅ E2E tests complete."
