# UX Metrics

This document defines practical quality targets for `thru` user experience.

## Goals

- make value obvious in under one minute
- keep handoff compact and paste-ready
- maintain high signal in harvested memory

## Metrics

## 1) Handoff token target

Target:

- standard handoff: <= 400 estimated tokens
- minimal handoff: <= 180 estimated tokens

Why:

- improves portability across models/tools
- reduces prompt overhead and repetition

How to inspect:

- run `thru bench-flow`
- check `handoff_token_estimate`

## 2) Candidate precision proxy (pin-rate)

Proxy metric:

```text
pin_rate_proxy = promoted / (promoted + rejected)
```

Target:

- >= 0.60 after normal usage

Why:

- high pin-rate suggests candidates are mostly useful

How to inspect:

- run `thru bench-flow` for synthetic baseline
- use `thru stats`, `thru candidates`, and review workflow in real tasks

## 3) First-value-time benchmark

Definition:

- elapsed local time to complete a synthetic first-value loop:
  - initialize task
  - seed memory
  - ingest response
  - produce continuation summary

Target:

- <= 1000 ms on typical dev hardware

How to inspect:

```bash
thru bench-flow
```

Key output:

- `first_value_ms`
- `handoff_ms`
- `ingest_ms`
- `continue_ms`

## Consolidated report

For a single machine-readable artifact:

```bash
thru qa-report --json
```

This includes:

- current handoff token estimate
- candidate pin-rate proxy
- response/candidate counts
- synthetic `bench-flow` timing metrics
- diff schema contract metadata

## Notes

- `bench-flow` is deterministic and local-only.
- It is intended for trend tracking, not absolute cross-machine benchmarking.
