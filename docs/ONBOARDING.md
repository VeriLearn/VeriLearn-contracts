# Developer Onboarding Guide

## Onboarding Checklist

| Phase | Duration | Tasks |
|---|---|---|
| Phase 1: Environment Setup | 10 min | Clone, install prerequisites, run setup script |
| Phase 2: Build & Test | 15 min | Build contracts, run tests, format code |
| Phase 3: Development Workflow | 20 min | Create branch, make change, commit, PR |
| Phase 4: E2E Testing (Optional) | 15 min | Start localnet, run E2E tests, stop localnet |

## Quick Start

```bash
git clone https://github.com/verilearn/VeriLearn-contracts.git
cd VeriLearn-contracts
./scripts/setup.sh

make build
make unit-test

cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings -D nonstandard-style
```

## Prerequisites

- Rust v1.75+
- Stellar CLI & Soroban CLI (installed by `setup.sh`)
- Docker (optional, for local testnet)
- Node.js v18+ (for E2E tests)

## Development Workflow

```bash
git checkout -b feature/your-feature-name
# make changes
cargo test
cargo fmt
cargo clippy
git push origin feature/your-feature-name
# open a pull request
```

## Environment Variables

| Variable | Description |
|---|---|
| `STELLAR_SECRET_KEY` | Stellar secret key for deployment |
| `SOROBAN_RPC_URL` | Custom RPC endpoint (optional) |
| `STRELLER_LOAD_MULTIPLIER` | Load test multiplier (default: 10) |
