# Refactor session — Ground truth

## Goal

Extract auth logic into a shared module.

## Constraints

- No breaking changes to existing API
- Must support both JWT and API key auth

## Changed files

- src/auth/mod.rs (new)
- src/auth/jwt.rs (extracted)
- src/auth/api_key.rs (extracted)
- src/api/middleware.rs (updated)

## Next steps

- Add unit tests for auth module
- Update middleware to use new module
- Document migration path

## Scenario type

Refactor/implementation planning. Focus: changed files, constraints, actions.
