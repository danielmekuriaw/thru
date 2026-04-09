# OAuth flow — Ground truth

## Goal

Implement OAuth PKCE flow for public clients.

## Decisions

- Use PKCE for public OAuth clients
- Use feature-flag rollout for refresh token rotation

## Risks

- Mobile session recovery may regress (if we change refresh token behavior or during rollout)

## Next steps

- Add integration tests for renewal path
- Add integration tests before enabling the flag

## Open questions

- Should refresh tokens rotate on every renewal, or only on explicit refresh?

## Relevant files

- src/auth/pkce.ts
- src/auth/refresh.ts
- tests/auth_refresh.test.ts

## Scenario type

Architecture/design session. Focus: decisions, tradeoffs, risks.
