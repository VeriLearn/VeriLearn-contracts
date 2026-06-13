# Code Style

## Formatting

All code must be formatted with `cargo fmt` before committing.

```bash
cargo fmt --all
```

## Linting

Zero warnings policy enforced via clippy:

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings -D nonstandard-style
```

## Naming Conventions

| Item | Convention | Example |
|---|---|---|
| Types / Structs | `PascalCase` | `CourseProgress` |
| Functions | `snake_case` | `update_progress` |
| Constants | `SCREAMING_SNAKE_CASE` | `MAX_LESSONS` |
| Storage keys | `PascalCase` enum variants | `DataKey::Progress(addr, id)` |

## Contract Structure

Each contract follows this layout:

1. `#![no_std]` + imports
2. TTL constants (`const X_TTL_BUMP: u32 = ...`)
3. `#[contracttype]` data structs
4. `#[contracttype] DataKey` enum
5. `#[contract]` struct
6. `#[contractimpl]` block
7. `#[cfg(test)]` module (unit tests)
8. `#[cfg(test)] mod property_tests` (if applicable)

## Storage Guidelines

- Always use `persistent` storage for per-user data (balances, progress, events).
- Always use `instance` storage for contract-level config (admin, total supply, gas limit).
- Call `extend_ttl` after every `persistent` write so entries don't expire unexpectedly.

```rust
const MY_TTL_BUMP: u32 = 518400; // ~30 days in ledgers

env.storage().persistent().set(&key, &value);
env.storage().persistent().extend_ttl(&key, MY_TTL_BUMP, MY_TTL_BUMP);
```

## Auth Pattern

Every state-changing function must call `address.require_auth()` as its first statement:

```rust
pub fn update_progress(env: Env, student: Address, ...) {
    student.require_auth();  // ← always first
    // ...
}
```

Privileged operations additionally verify the caller holds the `Admin` role.

## Error Handling

Use `assert!` with a descriptive message for precondition failures. Use `.expect("message")` for storage reads that should always succeed after initialization. Never use `unwrap()` on user-supplied data.

```rust
assert!(amount > 0, "amount must be positive");
let admin: Address = env.storage().instance().get(&DataKey::Admin).expect("not initialized");
```

## Test Structure

Each contract's `#[cfg(test)]` module should include:

- A `setup()` helper that registers the contract and returns a client
- Tests named `test_<what>_<expected_outcome>` (e.g. `test_transfer_preserves_sum`)
- At least one `#[should_panic]` test per function that has preconditions
