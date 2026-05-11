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
2. `#[contracttype]` data structs
3. `#[contracttype] DataKey` enum
4. `#[contract]` struct
5. `#[contractimpl]` block
6. `#[cfg(test)]` module
