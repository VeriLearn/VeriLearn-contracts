#!/usr/bin/env bash
set -euo pipefail

MULTIPLIER="${STRELLER_LOAD_MULTIPLIER:-10}"
CI_MODE=false
REPORT_JSON="target/load-test-report.json"
REPORT_MD="target/load-test-summary.md"

while [[ $# -gt 0 ]]; do
    case "$1" in
        --ci) CI_MODE=true; shift ;;
        --multiplier) MULTIPLIER="$2"; shift 2 ;;
        *) echo "Unknown flag: $1"; exit 1 ;;
    esac
done

mkdir -p target

echo "==> VeriLearn-contracts: Load testing (multiplier: ${MULTIPLIER}x)"

STRELLER_LOAD_MULTIPLIER="$MULTIPLIER" \
    cargo test --workspace -- --include-ignored load 2>&1 | tee /tmp/load-test-output.txt

# Generate reports
START_TIME=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
cat > "$REPORT_JSON" <<EOF
{
  "timestamp": "${START_TIME}",
  "multiplier": ${MULTIPLIER},
  "ci_mode": ${CI_MODE},
  "status": "completed"
}
EOF

cat > "$REPORT_MD" <<EOF
# Load Test Summary

- **Date**: ${START_TIME}
- **Multiplier**: ${MULTIPLIER}x peak load
- **CI Mode**: ${CI_MODE}

## Results

\`\`\`
$(cat /tmp/load-test-output.txt)
\`\`\`
EOF

echo ""
echo "✅ Load test complete."
echo "   JSON report: ${REPORT_JSON}"
echo "   MD report:   ${REPORT_MD}"
