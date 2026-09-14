# token

Manages the VeriLearn incentive token. Supports transfers, staking/unstaking, and admin-issued rewards. Total supply only grows via `reward`.

## Storage

| Key | Tier | Description |
|---|---|---|
| `Balance(Address)` | persistent | Liquid token balance |
| `Staked(Address)` | persistent | Staked token balance |
| `Admin` | instance | Contract admin address |
| `TotalSupply` | instance | Current total token supply |

TTL: all persistent entries are extended by ~30 days on every write.

## Functions

### `initialize(admin, initial_supply)`

Mints `initial_supply` to `admin`. Panics if `initial_supply < 0`.

### `balance(account) -> i128`

Returns the liquid balance. Returns `0` for unknown accounts.

### `staked_balance(account) -> i128`

Returns the staked balance. Returns `0` for unknown accounts.

### `total_supply() -> i128`

Returns current total supply (liquid + staked across all accounts).

### `transfer(from, to, amount)`

Moves `amount` from `from` to `to`. Requires auth from `from`.

- Panics if `amount <= 0` or `balance(from) < amount`.
- Does **not** change `total_supply`.

### `stake(account, amount)`

Moves `amount` from liquid to staked balance. Requires auth from `account`.

- Panics if `amount <= 0` or `balance(account) < amount`.

### `unstake(account, amount)`

Moves `amount` from staked back to liquid balance. Requires auth from `account`.

- Panics if `amount <= 0` or `staked_balance(account) < amount`.

### `reward(admin, to, amount)`

Admin-only: mints `amount` new tokens to `to`, increasing `total_supply`.

- Requires auth from `admin`.
- Panics if `admin` is not the stored admin address.
- Panics if `amount <= 0`.

## Lock behaviour

When the shared contract's global lock is set, `transfer`, `stake`, `unstake`, and `reward` panic with `"contract is locked"`. Read-only functions are unaffected.

## Invariants

- `transfer` preserves the sum `balance(from) + balance(to)`.
- `stake` then `unstake` of the same amount leaves balance unchanged.
- `balance(account) + staked_balance(account)` equals the total ever received by the account.
- `total_supply` only ever increases via `reward`.

See [Property Testing](../PROPERTY_TESTING.md) for the full invariant suite.
