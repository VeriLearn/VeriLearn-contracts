#!/usr/bin/env bash
set -euo pipefail

PROFILE="${PROFILE:-release}"
TARGET_DIR="target/wasm32-unknown-unknown/${PROFILE}"

echo "==> Building VeriLearn-contracts (profile: ${PROFILE})"

cargo build --profile "$PROFILE" --target wasm32-unknown-unknown --workspace

echo ""
echo "==> Built artifacts:"
find "$TARGET_DIR" -name "*.wasm" | while read -r wasm; do
    size=$(du -sh "$wasm" | cut -f1)
    echo "    ${size}  ${wasm}"
done

# Optional wasm-opt pass
if command -v wasm-opt &>/dev/null && [[ "${OPTIMIZE:-false}" == "true" ]]; then
    echo ""
    echo "==> Optimizing WASM with wasm-opt..."
    find "$TARGET_DIR" -name "*.wasm" | while read -r wasm; do
        wasm-opt -Oz --strip-debug -o "$wasm" "$wasm"
        echo "    Optimized: $wasm"
    done
fi

echo ""
echo "✅ Build complete."
