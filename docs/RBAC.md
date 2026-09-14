# RBAC Implementation

Role-Based Access Control is implemented in the `shared` contract.

## Roles

| Role | Description |
|---|---|
| `Admin` | Full access — can grant roles, upgrade contracts, manage settings |
| `Instructor` | Can create and manage course content |
| `Student` | Can enroll, record progress, and earn rewards |

## Usage

```rust
// Initialize with admin
SharedContract::initialize(env, admin);

// Grant a role
SharedContract::grant_role(env, admin, instructor_address, Role::Instructor);

// Check a role
let is_instructor = SharedContract::has_role(env, address, Role::Instructor);

// Require a role (panics if not held)
SharedContract::require_role(env, address, Role::Admin);
```

## Pattern in Contracts

Every privileged function across the contract suite calls `address.require_auth()` first. Outside of `shared` itself, no other contract currently calls into `shared`'s role checks for admin gating — `token`, `proxy`, `mobile-optimizer`, and `search` each store their own admin address at `initialize` time and compare the caller against it directly. Contracts that accept an optional `shared_contract` address use it only to check the global pause flag (`is_locked`), not for role checks.
