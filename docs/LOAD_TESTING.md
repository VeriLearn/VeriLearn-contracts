# Load Testing

## Running Load Tests

```bash
./scripts/load_test.sh
# or
make load-test
```

## Configuration

| Variable | Default | Description |
|---|---|---|
| `STRELLER_LOAD_MULTIPLIER` | `10` | Simulates N× peak load |

## CI Mode

```bash
./scripts/load_test.sh --ci
```

## Reports

Reports are written to `target/` after each run:

- `target/load-test-report.json` — machine-readable summary
- `target/load-test-summary.md` — human-readable summary
