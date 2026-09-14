# Security Guidelines

## Principles

- All privileged functions require `require_auth()` on the caller. A signature alone only proves *who* is calling — admin-gated functions (`token::reward`, `proxy::upgrade`/`rollback`, `mobile-optimizer::invalidate_cache`, `search::index_content`) additionally compare the caller against an admin address stored on that same contract at `initialize` time.
- The `shared` contract provides a separate, more granular RBAC scheme (`Admin`/`Instructor`/`Student` via `grant_role`/`has_role`/`require_role`). Other contracts currently only call into `shared` for the global pause flag (`is_locked`), not for admin checks.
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
