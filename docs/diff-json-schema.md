# Diff JSON Schema

This document defines the machine-readable output contract for:

```bash
thru diff --json
```

## Purpose

`thru diff --json` is intended for scripts and CI checks that need deterministic state-change reports.

## Current schema version

- `schema_version`: `"1.0"`

## Top-level fields

| Field | Type | Description |
|---|---|---|
| `schema_version` | string | Contract version for `thru diff --json` payload |
| `task` | string | Active task name |
| `baseline_snapshot` | string | Filesystem path of snapshot used as baseline |
| `total_changes` | number | Total added + removed item count across all kinds |
| `kinds` | array | Per-kind change sections |

## Kind entry fields

Each entry in `kinds` has:

| Field | Type | Description |
|---|---|---|
| `kind` | string | Context kind (`goal`, `decision`, custom type, etc.) |
| `added` | array of strings | Added item texts vs baseline |
| `removed` | array of strings | Removed item texts vs baseline |

## Example payload

```json
{
  "schema_version": "1.0",
  "task": "oauth-flow",
  "baseline_snapshot": "/repo/.thru/tasks/oauth-flow/snapshots/1731200000000.json",
  "total_changes": 3,
  "kinds": [
    {
      "kind": "goal",
      "added": [
        "Implement OAuth flow with PKCE"
      ],
      "removed": []
    },
    {
      "kind": "decision",
      "added": [
        "Use feature flags for refresh token rollout"
      ],
      "removed": []
    },
    {
      "kind": "risk",
      "added": [],
      "removed": [
        "Mobile session recovery may regress"
      ]
    }
  ]
}
```

## Determinism guarantees

- Kind ordering is deterministic.
- `added` / `removed` are deterministically ordered.
- `total_changes` equals sum of all `added` and `removed` lengths.

## Backward compatibility policy

Version format: `MAJOR.MINOR`

- **Major version bump (`2.0`, `3.0`, ...)**:
  - Breaking changes allowed.
  - Examples:
    - removing or renaming fields
    - changing field types
    - changing semantic meaning of existing fields

- **Minor version bump (`1.1`, `1.2`, ...)**:
  - Additive only (backward-compatible).
  - Examples:
    - adding new optional top-level fields
    - adding new optional fields within `kinds`

## Consumer guidance

For robust parsing in CI/scripts:

1. Validate `schema_version`.
2. Require the fields you depend on.
3. Ignore unknown fields for forward compatibility.

## Exit code policy (schema gating)

When using strict schema gating:

```bash
thru diff --json --schema-version <expected>
```

- Exit code `0`: success, schema accepted.
- Exit code `2`: schema mismatch (unsupported requested version).
- Exit code `1`: other runtime/usage errors.
