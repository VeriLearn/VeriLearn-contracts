#!/usr/bin/env bash
set -euo pipefail

NETWORK=""
CONTRACT=""
WASM=""
DRY_RUN=false

usage() {
    echo "Usage: $0 --network <local|testnet|mainnet> --contract <name> --wasm <path> [--dry-run]"
    exit 1
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --network)  NETWORK="$2";   shift 2 ;;
        --contract) CONTRACT="$2";  shift 2 ;;
        --wasm)     WASM="$2";      shift 2 ;;
        --dry-run)  DRY_RUN=true;   shift ;;
        *) usage ;;
    esac
done

[[ -z "$NETWORK" || -z "$CONTRACT" || -z "$WASM" ]] && usage

ENV_FILE=".env.${NETWORK}"
if [[ -f "$ENV_FILE" ]]; then
    # shellcheck disable=SC1090
    source "$ENV_FILE"
fi

: "${STELLAR_SECRET_KEY:?STELLAR_SECRET_KEY must be set}"
: "${SOROBAN_RPC_URL:=https://soroban-testnet.stellar.org}"

echo "==> Deploying '${CONTRACT}' to ${NETWORK}"
echo "    WASM:    ${WASM}"
echo "    RPC:     ${SOROBAN_RPC_URL}"
echo "    Dry-run: ${DRY_RUN}"

if [[ "$DRY_RUN" == "true" ]]; then
    echo "==> [DRY-RUN] Skipping actual deployment."
    exit 0
fi

CONTRACT_ID=$(stellar contract deploy \
    --wasm "$WASM" \
    --source "$STELLAR_SECRET_KEY" \
    --rpc-url "$SOROBAN_RPC_URL" \
    --network-passphrase "$(stellar network passphrase --network "$NETWORK")")

echo "==> Contract deployed: ${CONTRACT_ID}"
mkdir -p target
echo "$CONTRACT_ID" > "target/${CONTRACT}.${NETWORK}.id"
echo "✅ Contract ID saved to target/${CONTRACT}.${NETWORK}.id"
