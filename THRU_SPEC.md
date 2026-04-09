# THRU Specification

This document defines the stable, implementation-agnostic `thru` standard.

## Scope

The `thru` standard defines:

- workspace layout and artifact classes
- core domain semantics
- compatibility and versioning expectations
- machine-readable contract requirements

This document does **not** define default heuristic behavior. See `DEFAULT_PIPELINE.md`.

## Core model

`thru` models AI-assisted task reasoning as local, evolving memory:

- canonical task state
- candidate reasoning artifacts
- imported response records
- append-only operation history

## Required concepts

- **Task**: named unit of work with isolated memory.
- **Canonical state**: accepted/shared understanding for a task.
- **Candidate**: provisional reasoning artifact extracted from imported responses.
- **Response record**: immutable imported external text with metadata.
- **Operation log**: append-only event stream describing task evolution.
- **Anchor**: reference to relevant repository context (path/symbol).

## Standard boundaries

The standard guarantees model and persistence semantics, not UI text.

### In standard

- workspace artifact types
- persisted schema fields and meanings
- lifecycle statuses and invariants
- JSON contract version fields
- compatibility policy

### Out of standard

- exact cue-word lists
- exact confidence thresholds
- exact handoff prose formatting
- exact ranking heuristics

## Compatibility

- persisted artifacts use explicit `schema_version` where applicable
- major version bumps may introduce breaking schema changes
- minor version bumps are additive-only
- readers should ignore unknown fields for forward compatibility

## Normative machine outputs

Current machine-readable contracts:

- `thru diff --json`
- `thru reasoning --json`
- `thru qa-report --json`

Each contract must expose `schema_version` and document compatibility policy.

## Invariants

- local-first: no required network calls for core workflow
- append-only operation history
- deterministic ordering for machine-readable diffs/updates where documented
- canonical state represents accepted memory, not raw chat logs

## Stable Guarantees vs Tunable Defaults

Use this table to distinguish what downstream consumers can depend on long-term vs what may evolve as reference behavior.

| Area | Stable guarantee (contract-safe) | Tunable default (implementation policy) |
|---|---|---|
| Workspace structure | `.thru/` artifact classes and task layout remain specification-driven | Additional optional files may be added by future tooling |
| Persisted schemas | Field meanings for `state`, `candidates`, `responses`, `ops`, `meta` follow documented schema semantics | Non-breaking additive fields may appear over time |
| Candidate lifecycle | Status semantics (`new`, `reinforced`, `promoted`, `rejected`, `expired`) remain stable | Exact transition heuristics may evolve |
| JSON contracts | `diff`, `reasoning`, `updates`, `continue`, `qa-report` expose `schema_version` and documented payload contracts | Optional fields can be added in minor versions |
| Schema gating | `--schema-version` mismatch behavior and exit code `2` are stable for gated JSON commands | Supported version numbers advance with releases |
| Exit codes | `0` success, `1` runtime/usage error, `2` schema mismatch are stable | Error message wording may vary |
| Reliability guarantees | Single-writer lock and atomic-write guarantees are contract-level invariants | Internal helper implementations can change |
| Delta baseline semantics | `--delta` uses latest snapshot baseline by default; explicit baseline selection uses `--against` when supported | Exact presentation formatting of delta text can evolve |
| Context model | Built-in reasoning artifact categories and custom typed extensions are part of the model | Default extraction/promotion behavior per category can be tuned |
| Rendering semantics | Handoff and continue outputs represent canonical memory and/or deltas by command mode | Exact prose/section ordering of human-readable output is not normative |

Practical rule:

- Build integrations against **schemas + semantics + exit code policy**.
- Treat **heuristics, rankings, thresholds, and phrasing** as tunable defaults.
