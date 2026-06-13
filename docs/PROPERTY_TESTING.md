# Property Testing

The `token` contract uses property-based testing to verify invariants hold across a wide range of input values. Tests live in `contracts/token/src/lib.rs` under the `property_tests` module.

## Running the Property Tests

```bash
# All property tests for the token contract
cargo test -p token --lib property_tests

# With output
cargo test -p token --lib property_tests -- --nocapture
```

## Invariants Tested

### 1. Transfer preserves total balance

For any valid transfer amount, the sum of sender and recipient balances equals the sum before the transfer.

```
balance(from) + balance(to) is invariant under transfer(from, to, amount)
```

### 2. Stake / unstake identity

Staking then unstaking the same amount leaves the liquid balance unchanged and the staked balance at zero.

```
stake(account, N); unstake(account, N) => balance unchanged
```

### 3. Reward increases total supply exactly

Rewarding a student always increases `total_supply` by precisely the reward amount, regardless of other state.

```
total_supply_after - total_supply_before == reward_amount
```

### 4. Balance + staked equals original transfer

After receiving a transfer, a student's `balance + staked_balance` always equals the original transfer amount, regardless of how many stake/unstake cycles they perform.

```
balance(account) + staked_balance(account) == original_transfer
```

## Design Note

Soroban contracts use `#![no_std]`, which is incompatible with the `proptest` crate's std-dependent runtime. The VeriLearn property tests are implemented as **parameter-sweep loops** — each test runs the invariant check over a representative set of values covering boundary cases, typical values, and large values. This gives equivalent coverage for Soroban contracts without requiring external dependencies.

If you need fully randomized property testing, run the logic in a thin Rust wrapper crate (with std) that calls into the contract logic directly, then use `proptest` there.
