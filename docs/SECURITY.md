# Security Guidelines

## Principles

- All privileged functions require `require_auth()` on the caller.
- Role-Based Access Control (RBAC) is enforced via the `shared` contract.
- Reentrancy is prevented by design — Soroban's execution model is single-threaded per invocation.
- Integer overflow is caught by Rust's `overflow-checks = true` in release profile.

## Reporting Vulnerabilities

Please do **not** open public issues for security vulnerabilities. Email the maintainers directly or use GitHub's private security advisory feature.

## Audit Status

| Contract | Status |
|---|---|
| analytics | Pending |
| token | Pending |
| shared | Pending |
| mobile-optimizer | Pending |
| progress | Pending |
| proxy | Pending |
| search | Pending |
| student-progress-tracker | Pending |
