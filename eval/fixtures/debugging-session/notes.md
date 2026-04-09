# Debugging session — Ground truth

## Goal

Fix intermittent 500 errors on the checkout endpoint.

## Discovered causes

- Redis connection pool exhaustion under load
- Timeout too short for slow downstream

## Rejected hypotheses

- Database deadlock (ruled out)
- Memory leak (ruled out)

## Next steps

- Increase Redis pool size
- Add circuit breaker for downstream
- Add integration test for load scenario

## Relevant files

- src/checkout/service.rs
- src/redis/pool.rs
- config.toml

## Scenario type

Debugging session. Focus: discovered causes, rejected hypotheses, next steps.
