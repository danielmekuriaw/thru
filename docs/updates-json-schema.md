# Updates JSON Schema

This document defines the machine-readable output contract for:

```bash
thru updates --json
```

## Purpose

`thru updates --json` provides a compact feed of recent reasoning deltas for CI and tool integrations.

## Current schema version

- `schema_version`: `"1.0"`

## Top-level fields

| Field | Type | Description |
|---|---|---|
| `schema_version` | string | Contract version for `thru updates --json` payload |
| `task` | string | Active task name |
| `generated_at` | string | RFC3339 report generation timestamp |
| `updates` | array | Recent update entries |

## Update entry fields

| Field | Type | Description |
|---|---|---|
| `timestamp` | string | Operation timestamp |
| `category` | string | Update category (`response_ingested`, `candidate_harvested`, `candidate_promoted`, `candidate_rejected`) |
| `source` | string (optional) | Source label for response-ingested updates |
| `detail` | string (optional) | Candidate text or id detail |

## Example payload

```json
{
  "schema_version": "1.0",
  "task": "oauth-flow",
  "generated_at": "2026-03-07T12:00:00Z",
  "updates": [
    {
      "timestamp": "2026-03-07T11:59:00Z",
      "category": "response_ingested",
      "source": "claude"
    },
    {
      "timestamp": "2026-03-07T11:59:00Z",
      "category": "candidate_promoted",
      "detail": "Use PKCE for public clients"
    }
  ]
}
```

## Exit code policy (schema gating)

When using strict schema gating:

```bash
thru updates --json --schema-version <expected>
```

- Exit code `0`: success, schema accepted.
- Exit code `2`: schema mismatch (unsupported requested version).
- Exit code `1`: other runtime/usage errors.
