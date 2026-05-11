# Property-Based Testing

VeriLearn-contracts uses [proptest](https://github.com/proptest-rs/proptest) to verify contract invariants with random inputs.

## Running Property Tests

```bash
cargo test -p token --lib property_tests
```

## Writing Property Tests

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn transfer_preserves_total_supply(amount in 1i128..1_000_000i128) {
        // setup env, assert invariant holds for any valid amount
    }
}
```

## Invariants Tested

- Token transfers preserve total supply
- Progress completion percentage is always 0–100
- Staked balance never exceeds total balance
