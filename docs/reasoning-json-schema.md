# Reasoning JSON Schema

This document defines the machine-readable output contract for:

```bash
thru reasoning --json
```

## Purpose

`thru reasoning --json` is intended for CI and tooling that need a compact, deterministic view of reasoning artifacts and links.

## Current schema version

- `schema_version`: `"1.0"`

## Top-level fields

| Field | Type | Description |
|---|---|---|
| `schema_version` | string | Contract version for `thru reasoning --json` payload |
| `task` | string | Active task name |
| `objective` | string | Primary objective from canonical goals (or `"none"`) |
| `links` | array | Decision-centered reasoning links |
| `open_questions` | array of strings | Top open questions from canonical state |
| `graph` | object | Explicit reasoning graph (`nodes`, `edges`) |

## Link fields

Each entry in `links` has:

| Field | Type | Description |
|---|---|---|
| `decision` | string | Canonical decision text |
| `risks` | array of strings | Linked risks |
| `next_steps` | array of strings | Linked near-term actions |

## Graph fields

`graph.nodes[]` entries:

| Field | Type | Description |
|---|---|---|
| `id` | string | Stable node id within payload |
| `kind` | string | Node kind (`goal`, `decision`, `risk`, `next_step`, `question`) |
| `text` | string | Human-readable artifact text |

`graph.edges[]` entries:

| Field | Type | Description |
|---|---|---|
| `from` | string | Source node id |
| `to` | string | Target node id |
| `relation` | string | Edge semantic (`supports`, `introduces_risk`, `drives_action`, `open_question`) |

## Example payload

```json
{
  "schema_version": "1.0",
  "task": "oauth-flow",
  "objective": "Implement OAuth with PKCE",
  "links": [
    {
      "decision": "Use PKCE for public clients",
      "risks": ["PKCE verifier storage bug could break login"],
      "next_steps": ["Add PKCE integration tests"]
    }
  ],
  "open_questions": ["Should refresh tokens rotate on each renewal?"],
  "graph": {
    "nodes": [
      {"id": "goal:0", "kind": "goal", "text": "Implement OAuth with PKCE"},
      {"id": "decision:0", "kind": "decision", "text": "Use PKCE for public clients"}
    ],
    "edges": [
      {"from": "goal:0", "to": "decision:0", "relation": "supports"}
    ]
  }
}
```

## Stability policy

Version format: `MAJOR.MINOR`

- **Major bump**: breaking changes (field rename/removal/type changes).
- **Minor bump**: additive changes only (new optional fields).

## Consumer guidance

For robust parsing:

1. Validate `schema_version`.
2. Require only fields you depend on.
3. Ignore unknown fields for forward compatibility.

## Exit code policy (schema gating)

When using strict schema gating:

```bash
thru reasoning --json --schema-version <expected>
```

- Exit code `0`: success, schema accepted.
- Exit code `2`: schema mismatch (unsupported requested version).
- Exit code `1`: other runtime/usage errors.
