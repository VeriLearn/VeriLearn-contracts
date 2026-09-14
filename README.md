# VeriLearn-contracts

[![CI](https://github.com/verilearn/VeriLearn-contracts/actions/workflows/ci.yml/badge.svg)](https://github.com/verilearn/VeriLearn-contracts/actions/workflows/ci.yml)
[![E2E Tests](https://github.com/verilearn/VeriLearn-contracts/actions/workflows/e2e.yml/badge.svg)](https://github.com/verilearn/VeriLearn-contracts/actions/workflows/e2e.yml)
[![Release](https://github.com/verilearn/VeriLearn-contracts/actions/workflows/release.yml/badge.svg)](https://github.com/verilearn/VeriLearn-contracts/actions/workflows/release.yml)
[![License](https://img.shields.io/github/license/verilearn/VeriLearn-contracts)](LICENSE)

VeriLearn-contracts is a production-ready suite of Stellar smart contracts built with [Soroban](https://soroban.stellar.org), powering the **VeriLearn** blockchain education platform. It provides secure, efficient on-chain logic for educational credentialing, learning analytics, token incentives, and granular progress tracking — designed for educational institutions, online learning platforms, and EdTech developers who need reliable blockchain infrastructure for verifiable learning achievements.

---

## Table of Contents

- [Overview](#overview)
- [How It Works](#how-it-works)
- [Architecture](#architecture)
- [Smart Contracts](#smart-contracts)
- [Prerequisites](#prerequisites)
- [Quick Start](#quick-start)
- [Development](#development)
- [Testing](#testing)
- [Deployment](#deployment)
- [Release Management](#release-management)
- [Repository Structure](#repository-structure)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)

---

## Overview

VeriLearn-contracts is built on the **Stellar network** using the **Soroban** smart contract platform. Soroban contracts are written in Rust, compiled to WebAssembly (WASM), and executed deterministically on-chain. This repository is a Cargo workspace containing eight independent contracts that together form the complete on-chain backend for the VeriLearn platform.

Key capabilities:

- **Verifiable learning records** — student progress and completions are stored immutably on-chain
- **Token incentives** — students earn and stake VeriLearn tokens as they complete courses
- **Role-based access control** — admins, instructors, and students each have scoped permissions
- **Upgradeable contracts** — the proxy pattern allows logic upgrades without losing state
- **Mobile-aware caching** — content hashes are cached on-chain to support offline-first mobile clients
- **Search and discovery** — course content is indexed on-chain with per-user saved searches

---

## How It Works

### On-chain data flow

```
Student completes a lesson
        │
        ▼
progress contract  ──► records completed_lessons / total_lessons
        │
        ▼
student-progress-tracker  ──► records per-module score, attempts, timestamp
        │
        ▼
analytics contract  ──► records a LearningEvent (type, score, timestamp)
        │
        ▼
token contract  ──► admin issues reward tokens to the student
```

### Authentication model

Every state-changing function requires the caller to sign the transaction (`address.require_auth()`). This means no function can be called on behalf of another address without an explicit on-chain signature — but a signature alone only proves *who* is calling, not that they're *allowed* to. Privileged operations (issuing rewards, upgrading contracts, indexing content, invalidating cache) additionally compare the caller against an admin address stored on that same contract at `initialize` time (`token`, `proxy`, `mobile-optimizer`, `search`). The `shared` contract's own `grant_role`/`has_role`/`require_role` provide a separate, more granular RBAC scheme (`Admin`/`Instructor`/`Student`) that other contracts can call into for the global pause flag (`is_locked`) but do not currently use for admin checks.

### Storage model

Soroban provides three storage tiers used across the contracts:

| Tier | Used for |
|---|---|
| `instance` | Contract-level config: admin address, total supply, gas limits |
| `persistent` | Per-user data: balances, progress records, cached content, events |
| `temporary` | Not used — all VeriLearn data is intended to persist |

---

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    VeriLearn Platform                   │
│  (web / mobile clients calling Soroban RPC)             │
└────────────────────────┬────────────────────────────────┘
                         │
          ┌──────────────▼──────────────┐
          │         proxy contract       │  ← upgradeable entry point
          └──────────────┬──────────────┘
                         │
     ┌───────────────────┼───────────────────┐
     │                   │                   │
     ▼                   ▼                   ▼
analytics           token              shared (RBAC)
progress      student-progress-    mobile-optimizer
search              tracker
```

The `shared` contract acts as the authority for role management. All other contracts that need access control call into it. The `proxy` contract stores the current implementation address and version, enabling admin-controlled upgrades with one-step rollback.

---

## Smart Contracts

### `analytics`

Tracks learning activity across the platform. An admin initializes the contract, then students emit `LearningEvent` records containing a course ID, event type (e.g. `complete`, `quiz`, `view`), Unix timestamp, and score. Events are stored per-student in persistent storage and can be queried in full. A `get_course_completion_rate` function provides aggregate stats per course.

**Key functions:**
- `initialize(admin)` — sets the contract admin
- `record_event(event)` — student signs and appends a `LearningEvent` to their history
- `get_student_events(student)` — returns all events for a student
- `get_course_completion_rate(course_id)` — returns a `CourseStats` struct with `total`, `completions`, and `rate_pct` (0–100)

---

### `token`

Manages the VeriLearn incentive token. The admin mints an initial supply on initialization. Students receive tokens via peer transfers or admin-issued rewards. Tokens can be staked, moving them from the liquid balance into a separate staked balance. The total supply grows only when the admin calls `reward`.

**Key functions:**
- `initialize(admin, initial_supply, shared_contract)` — mints initial supply to admin; `shared_contract` is optional (pass `None` to disable lock checking)
- `transfer(from, to, amount)` — signed transfer between accounts
- `stake(account, amount)` — moves tokens from liquid to staked balance
- `unstake(account, amount)` — moves tokens from staked back to liquid balance
- `staked_balance(account)` — returns staked amount
- `reward(admin, to, amount)` — admin-only: mints new tokens to a student
- `total_supply()` — returns current total supply

---

### `shared`

The RBAC (Role-Based Access Control) utility contract used by all other contracts. Defines three roles — `Admin`, `Instructor`, `Student` — stored per-address in instance storage. Provides `grant_role`, `has_role`, and `require_role` helpers. Also manages a global `locked` flag that can be used to pause contract operations.

**Key functions:**
- `initialize(admin)` — registers the deployer as Admin
- `grant_role(admin, account, role)` — Admin-only: assigns a role to an address
- `has_role(account, role)` — returns true/false
- `require_role(account, role)` — panics with "unauthorized" if role not held
- `set_locked(admin, locked)` / `is_locked()` — global pause mechanism

---

### `progress`

A lightweight course-level progress tracker. Students enroll in a course by specifying the total number of lessons. They then call `update_progress` with the number of completed lessons. The contract validates the count doesn't exceed the total and automatically marks the course as `completed` when all lessons are done.

**Key functions:**
- `enroll(student, course_id, total_lessons)` — creates a progress record
- `update_progress(student, course_id, completed_lessons)` — updates lesson count
- `get_progress(student, course_id)` — returns the full `CourseProgress` struct
- `is_completed(student, course_id)` — returns a boolean completion flag

---

### `student-progress-tracker`

A more granular tracker that operates at the module level within a course. Each module record stores a score (0–100), attempt count, completion flag, and a completion timestamp. Modules are stored in a `Map<Symbol, ModuleProgress>` keyed by module ID, allowing random access to any module's state. A `completion_percentage` function computes what fraction of modules in a course are marked complete.

**Key functions:**
- `record_module(student, course_id, module)` — upserts a `ModuleProgress` record
- `get_module(student, course_id, module_id)` — retrieves a single module's state
- `get_course_progress(student, course_id)` — returns the full module map for a course
- `completion_percentage(student, course_id)` — returns 0–100 integer percentage

---

### `proxy`

Implements the upgradeable contract pattern. Stores the address of the current implementation contract, a version counter, and the previous implementation address. Admins can upgrade to a new implementation in one transaction and roll back to the previous one if needed. The version counter increments on every upgrade.

**Key functions:**
- `initialize(admin, implementation)` — sets v1 implementation, version = 1
- `upgrade(admin, new_implementation)` — saves current as previous, sets new, version++
- `rollback(admin)` — restores the previous implementation address
- `get_implementation()` — returns current implementation address
- `get_version()` — returns current version number

---

### `search`

Provides on-chain content indexing and search. Admins index content by ID and title. Any caller can search by content ID to retrieve a `SearchResult` (id, title, relevance score). Users can save named searches and retrieve them later. A per-user search count is maintained for analytics.

**Key functions:**
- `initialize(admin, shared_contract)` — sets the stored admin address; `shared_contract` is optional (pass `None` to disable lock checking)
- `index_content(admin, content_id, title)` — admin-only: verifies `admin` against the stored admin address before indexing content
- `search(query)` — returns a `SearchResult` if the content ID is indexed
- `save_search(user, name, query)` — saves a named search query for a user
- `get_saved_search(user, name)` — retrieves a previously saved query
- `get_search_count(user)` — returns how many searches a user has saved

---

### `mobile-optimizer`

Supports offline-first mobile clients by caching content metadata on-chain. Each `CachedContent` entry stores a content ID, a data hash (for integrity verification), a compression flag, and a cache timestamp. The admin sets a gas limit at initialization to bound on-chain computation. Cache entries can be invalidated by the admin.

**Key functions:**
- `initialize(admin, gas_limit)` — sets admin and gas budget
- `cache_content(caller, content)` — stores a `CachedContent` entry
- `get_cached(content_id)` — retrieves cached content metadata
- `invalidate_cache(admin, content_id)` — removes a cache entry
- `get_gas_limit()` — returns the configured gas limit

---

## Prerequisites

| Tool | Version | Notes |
|---|---|---|
| Rust | v1.75+ | With `wasm32-unknown-unknown` target |
| Stellar CLI | v26.1.0 | Installed by `setup.sh` (includes the Soroban CLI) |
| Docker | any | Optional — for local testnet |
| Node.js | v18+ | Required for E2E tests only |

---

## Quick Start

```bash
# 1. Clone
git clone https://github.com/verilearn/VeriLearn-contracts.git
cd VeriLearn-contracts

# 2. Install all prerequisites automatically
./scripts/setup.sh

# 3. Build all contracts to WASM
./scripts/build.sh

# 4. Run all unit tests
cargo test
```

---

## Development

```bash
# Build (debug-optimized WASM)
make build

# Build (production-optimized, smallest WASM size)
make build-prod

# Run unit tests
make unit-test

# Format code
make fmt

# Lint (zero warnings enforced)
make lint

# Run all checks (fmt + lint + test)
make check
```

All contracts are built in parallel via Cargo workspaces. Incremental rebuild times are typically under 3 seconds. Set `SCCACHE_DIR` to enable sccache for even faster dependency recompilation.

### Adding a new contract

1. Create `contracts/<name>/Cargo.toml` and `contracts/<name>/src/lib.rs`
2. Add `"contracts/<name>"` to the `members` array in the root `Cargo.toml`
3. Follow the contract structure in [Code Style](docs/CODE_STYLE.md): data types → `DataKey` enum → `#[contract]` struct → `#[contractimpl]` block → `#[cfg(test)]`

---

## Testing

### Unit tests

Each contract has an embedded `#[cfg(test)]` module using Soroban's test utilities (`Env::default()`, `mock_all_auths()`, `Address::generate()`). These run entirely in-process with no network required.

```bash
cargo test                          # all contracts
cargo test -p token                 # single contract
cargo test -p token -- --nocapture  # with stdout
```

### Property-based tests

The `token` contract includes property tests using `proptest` to verify invariants (e.g. transfers always preserve total supply) across thousands of random inputs.

```bash
cargo test -p token --lib property_tests
```

### Load tests

Simulates N× peak load against the contract suite. Writes JSON and Markdown reports to `target/`.

```bash
./scripts/load_test.sh                        # default 10× multiplier
./scripts/load_test.sh --multiplier 50        # custom multiplier
./scripts/load_test.sh --ci                   # CI-safe mode
```

Reports: `target/load-test-report.json`, `target/load-test-summary.md`

### End-to-end tests

Runs the full integration suite against a live local Soroban network: builds contracts, starts the network, deploys all contracts, runs Jest tests, then tears down.

```bash
./scripts/run-e2e-tests.sh
```

Requires Node.js v18+. E2E test source is in `e2e-tests/`.

---

## Deployment

```bash
./scripts/deploy.sh \
  --network <local|testnet|mainnet> \
  --contract <name> \
  --wasm <path/to/contract.wasm> \
  [--dry-run]
```

**Required environment variable:**

```bash
export STELLAR_SECRET_KEY="your_stellar_secret_key"
```

**Optional:**

```bash
export SOROBAN_RPC_URL="https://your-custom-rpc.com"
```

Network-specific settings are loaded from `.env.<network>` files automatically. After a successful deployment the contract ID is saved to `target/<name>.<network>.id`.

**Example — dry-run to testnet:**

```bash
./scripts/deploy.sh --network testnet --contract token \
  --wasm target/wasm32-unknown-unknown/release/token.wasm --dry-run
```

---

## Release Management

The release system validates, builds, checksums, tags, and publishes artifacts in one command.

```bash
# 1. Validate readiness (fmt, clippy, tests, build, tag availability)
./scripts/pre-release-validation.sh v1.2.3

# 2. Create the release (runs validation, then tags and pushes)
./scripts/release.sh -y v1.2.3
```

The release script:
1. Runs `pre-release-validation.sh` — fails fast if anything is broken
2. Builds optimized WASM artifacts
3. Generates `checksums.sha256` for all WASM files
4. Creates and pushes a git tag
5. The `release.yml` GitHub Actions workflow picks up the tag and publishes a GitHub Release with WASM artifacts attached

---

## Repository Structure

```
VeriLearn-contracts/
├── contracts/
│   ├── analytics/                  # Learning event tracking
│   ├── token/                      # Incentive token with staking
│   ├── shared/                     # RBAC + utilities
│   ├── mobile-optimizer/           # On-chain content cache
│   ├── progress/                   # Course-level progress
│   ├── proxy/                      # Upgradeable contract pattern
│   ├── search/                     # Content indexing + saved searches
│   └── student-progress-tracker/   # Module-level progress + scoring
├── e2e-tests/
│   ├── contracts.test.js           # Jest integration tests
│   └── package.json
├── docs/
│   ├── ONBOARDING.md
│   ├── SECURITY.md
│   ├── RBAC.md
│   ├── LOAD_TESTING.md
│   ├── PROPERTY_TESTING.md
│   └── CODE_STYLE.md
├── scripts/
│   ├── setup.sh                    # Install all prerequisites
│   ├── build.sh                    # Build all contracts to WASM
│   ├── deploy.sh                   # Deploy to any network
│   ├── run-e2e-tests.sh            # Full E2E test runner
│   ├── load_test.sh                # Load testing suite
│   ├── pre-release-validation.sh   # Pre-release checks
│   └── release.sh                  # Automated release creation
├── .github/
│   └── workflows/
│       ├── ci.yml                  # Lint + test + build on every PR
│       ├── e2e.yml                 # E2E tests on main branch pushes
│       └── release.yml             # Publish GitHub Release on tag push
├── Cargo.toml                      # Workspace definition
├── Makefile                        # Developer shortcuts
├── mkdocs.yml                      # Documentation site config
└── .pre-commit-config.yaml         # Pre-commit hooks (fmt + clippy)
```

---

## Documentation

- [Developer Onboarding](docs/ONBOARDING.md) — step-by-step setup for new contributors
- [Security Guidelines](docs/SECURITY.md) — auth model, vulnerability reporting, audit status
- [RBAC Implementation](docs/RBAC.md) — role system design and usage examples
- [Load Testing](docs/LOAD_TESTING.md) — configurable load variables and report format
- [Property Testing](docs/PROPERTY_TESTING.md) — invariant testing with proptest
- [Code Style](docs/CODE_STYLE.md) — naming conventions and contract structure

Documentation site (MkDocs): run `mkdocs serve` locally or visit the published GitHub Pages site.

---

## Contributing

1. Fork the repository
2. Create a branch: `git checkout -b feature/your-feature`
3. Make your changes with clear commit messages
4. Ensure all checks pass: `make check`
5. Push and open a pull request with a description of what changed and why

Install pre-commit hooks to catch formatting issues before committing:

```bash
pip install pre-commit
pre-commit install
```

---

## License

This project is licensed under the terms specified in the [LICENSE](LICENSE) file.
