# Reliability Guarantees

This document defines the core reliability invariants for `thru` storage behavior.

## Scope

Applies to workspace-local persistence under `.thru/`, including:

- workspace config
- task metadata
- canonical state
- candidate stores
- imported responses
- snapshots

## Invariants

## 1) Single-writer lock for mutating flows

`thru` uses a workspace lock file at:

```text
.thru/.lock
```

### Semantics

- Mutating operations acquire lock before writes.
- If lock exists, command fails with a workspace-locked error.
- Lock is released on process exit via guard drop.

### Covered mutating commands

- `init`
- `switch` / `use`
- `add ...`
- ingest path (`ingest`, `capture`, `paste`, `quick`)
- `pin`
- `drop`
- `snapshot --save`

Read-only commands do not require lock.

## 2) Atomic writes for critical files

Critical file writes follow:

1. write to temp file in same directory
2. flush and `sync_all`
3. atomic `rename` over destination

This prevents partial-file corruption during crashes/interruption.

### Covered write targets

- `.thru/config.toml`
- `.thru/tasks/<task>/meta.json`
- `.thru/tasks/<task>/state.json`
- `.thru/tasks/<task>/candidates.jsonl` (rewrite path)
- `.thru/tasks/<task>/responses/*.json`
- `.thru/tasks/<task>/snapshots/*.json`

Append-only logs (`ops.log`) still use append semantics by design.

## 3) Backward-compatible state schema versioning

`TaskState` includes:

```json
{
  "schema_version": 1
}
```

Deserialization is backward-compatible for older state files via serde defaults.

## Failure behavior

## Lock contention

- Failure mode: workspace lock already present.
- Expected action: retry command once lock is released.

## Write interruption

- Temp-file + rename strategy ensures destination file is either old or new version.
- No partial destination file should be observed.

## Contributor guidance

When adding new persisted files or mutating commands:

1. Use atomic write helper for full-file writes.
2. Ensure command acquires workspace lock before mutating state.
3. Preserve append-only semantics for event/history logs unless explicitly redesigned.
4. Add integration tests for new reliability-sensitive paths.

## Operational commands

- `thru migrate [--to 1]`: rewrites task state files to the supported schema version.
- `thru repair`: restores missing task artifacts (`meta.json`, `state.json`, logs, response/snapshot dirs) and normalizes persisted anchors.
