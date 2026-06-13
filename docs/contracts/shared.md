# shared

The RBAC (Role-Based Access Control) utility contract. Manages roles and a global pause lock used by all other contracts.

## Storage

| Key | Tier | Description |
|---|---|---|
| `Role(Address)` | instance | Role assigned to an address |
| `Locked` | instance | Global pause flag |

## Roles

| Role | Description |
|---|---|
| `Admin` | Full access — grant roles, pause contracts |
| `Instructor` | Can create and manage course content |
| `Student` | Can enroll, record progress, earn rewards |

## Functions

### `initialize(admin)`

Registers `admin` as `Role::Admin` and sets locked = false.

### `grant_role(admin, account, role)`

Assigns `role` to `account`. Requires auth from `admin` and that `admin` holds `Role::Admin`.

### `has_role(account, role) -> bool`

Returns `true` if `account` holds `role`.

### `require_role(account, role)`

Panics with `"unauthorized: missing role"` if `account` does not hold `role`.

### `validate_not_empty(env, value) -> bool`

Returns `true` if `value` is not the void symbol.

### `set_locked(admin, locked)`

Sets the global pause flag. Requires auth from `admin` with `Role::Admin`.

### `is_locked() -> bool`

Returns the current lock state.

### `check_not_locked()`

Panics with `"contract is locked"` if the lock is set. Called at the top of pauseable functions in other contracts.

## Usage pattern

```rust
// In another contract's state-changing function:
let shared_client = SharedContractClient::new(&env, &shared_contract_id);
shared_client.check_not_locked();

// Grant a role
shared_client.grant_role(&admin, &instructor, &Role::Instructor);

// Verify a role
shared_client.require_role(&caller, &Role::Instructor);
```

See [RBAC](../RBAC.md) for the full role design documentation.
