# Load Testing

VeriLearn-contracts includes a configurable load test suite that simulates N× peak load against all contracts. It produces JSON and Markdown reports in `target/`.

## Quick Start

```bash
# Default run — 10× baseline load
./scripts/load_test.sh

# Custom multiplier
./scripts/load_test.sh --multiplier 50

# CI mode — exits non-zero on any failure
./scripts/load_test.sh --ci
```

## Configuration

| Variable | Flag | Default | Description |
|---|---|---|---|
| `STRELLER_LOAD_MULTIPLIER` | `--multiplier N` | `10` | Scales all operation counts by N |
| — | `--ci` | false | Exits 1 on scenario failure |

## Baseline Operation Counts

| Scenario | Contract | Baseline ops | At 10× |
|---|---|---|---|
| Learning events | `analytics` | 50 | 500 |
| Token transfers | `token` | 20 | 200 |
| Search + save | `search` | 30 | 300 |
| Module records | `student-progress-tracker` | 40 | 400 |

Each baseline represents a realistic single-user, single-course session. The multiplier simulates concurrent users.

## Reports

After a run, two report files are created:

- `target/load-test-report.json` — machine-readable, suitable for CI artefact storage or dashboards
- `target/load-test-summary.md` — human-readable Markdown table

### Example JSON report

```json
{
  "timestamp": "2026-06-13T18:00:00Z",
  "multiplier": 10,
  "elapsed_seconds": 42,
  "scenarios": {
    "analytics": { "operations": 500, "passed": true },
    "token":     { "operations": 200, "passed": true },
    "search":    { "operations": 300, "passed": true },
    "tracker":   { "operations": 400, "passed": true }
  }
}
```

## Implementation Note

The load test currently uses Soroban's in-process test environment (via `cargo test`) as its invocation substrate. Each Soroban test invocation goes through the full contract execution path including auth, storage reads/writes, and ledger ledger state management — making it a valid functional proxy for on-chain gas and CPU cost. Full network-level load testing requires a running Soroban node and `stellar contract invoke` calls; see `run-e2e-tests.sh` for that flow.
