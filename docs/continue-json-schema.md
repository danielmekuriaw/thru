# Continue JSON Schema

This document defines the machine-readable output contract for:

```bash
thru continue --json
```

## Purpose

`thru continue --json` provides a compact "what changed / what next" continuation summary for CI and tooling integrations.  
With `--delta`, it scopes output to changes since latest snapshot baseline.
Use `--against <snapshot-path>` with `--delta` to select an explicit baseline.

## Current schema version

- `schema_version`: `"1.0"`

## Top-level fields

| Field | Type | Description |
|---|---|---|
| `schema_version` | string | Contract version for `thru continue --json` payload |
| `task` | string | Active task name |
| `generated_at` | string | RFC3339 report generation timestamp |
| `delta_mode` | boolean | Whether report is delta-scoped |
| `baseline_snapshot` | string (optional) | Snapshot path used as delta baseline |
| `last_response` | object (optional) | Last imported response source + preview |
| `recent_updates` | array | Recent update entries (same shape as `thru updates --json`) |
| `top_active_findings` | array | Highest-confidence active findings |
| `currently_important` | array | Current important highlights (decision/risk/next_step) |
| `next_steps` | array of strings | Prioritized next steps |

## Item fields

`last_response`:

| Field | Type | Description |
|---|---|---|
| `source` | string | Response source label |
| `preview` | string | First-line preview |

`top_active_findings[]`:

| Field | Type | Description |
|---|---|---|
| `kind` | string | Finding kind |
| `text` | string | Finding text |
| `confidence` | number | Confidence from 0.0 to 1.0 |

`currently_important[]`:

| Field | Type | Description |
|---|---|---|
| `kind` | string | Importance kind (`decision`, `risk`, `next_step`) |
| `text` | string | Item text |

## Example payload

```json
{
  "schema_version": "1.0",
  "task": "oauth-flow",
  "generated_at": "2026-03-07T12:30:00Z",
  "delta_mode": false,
  "last_response": {
    "source": "claude",
    "preview": "I recommend using PKCE for public OAuth clients."
  },
  "recent_updates": [
    {
      "timestamp": "2026-03-07T12:29:00Z",
      "category": "candidate_promoted",
      "detail": "Use PKCE for public clients"
    }
  ],
  "top_active_findings": [
    {
      "kind": "risk",
      "text": "Mobile session recovery may regress",
      "confidence": 0.83
    }
  ],
  "currently_important": [
    {
      "kind": "decision",
      "text": "Use PKCE for public clients"
    }
  ],
  "next_steps": [
    "Implement refresh handler",
    "Add integration tests"
  ]
}
```

## Exit code policy (schema gating)

When using strict schema gating:

```bash
thru continue --json --schema-version <expected>
```

- Exit code `0`: success, schema accepted.
- Exit code `2`: schema mismatch (unsupported requested version).
- Exit code `1`: other runtime/usage errors.
