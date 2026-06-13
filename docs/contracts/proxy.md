# proxy

Implements the upgradeable contract pattern. Stores the current implementation address, a version counter, and the previous implementation for one-step rollback.

## Storage

| Key | Tier | Description |
|---|---|---|
| `Implementation` | instance | Current implementation contract address |
| `PreviousImpl` | instance | Previous implementation (for rollback) |
| `Admin` | instance | Contract admin address |
| `Version` | instance | Monotonically incrementing version counter |

## Functions

### `initialize(admin, implementation)`

Sets the initial implementation address and `version = 1`.

- Requires auth from `admin`.

### `upgrade(admin, new_implementation)`

Saves the current implementation as `PreviousImpl`, sets `new_implementation` as current, and increments `version`.

- Requires auth from `admin`.
- Panics if caller is not the stored admin.
- Panics with `"not initialized"` if called before `initialize`.

### `rollback(admin)`

Restores `PreviousImpl` as the current implementation.

- Requires auth from `admin`.
- Panics with `"no previous implementation"` if no upgrade has been performed.

### `get_implementation() -> Address`

Returns the current implementation address.

### `get_version() -> u32`

Returns the current version number (starts at 1, increments on every `upgrade`).

## Upgrade flow

```
deploy proxy  →  initialize(admin, v1)   version = 1
                      │
              upgrade(admin, v2)         version = 2, previous = v1
                      │
              rollback(admin)            version = 2, current = v1
```

Note: rollback restores the implementation address only — it does not decrement the version counter.
