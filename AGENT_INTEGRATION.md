# Agent Integration Guide

This guide describes how to use `thru` from automation, agents, and other tools. All important commands support machine-readable output.

## Core principle

Every important operation is available:
- via CLI with `--json`
- against a stable workspace format (`.thru/tasks/<task>/`)
- with stable exit codes

## JSON coverage

| Command | JSON output | Key fields |
|---------|-------------|------------|
| `thru state --json` | Full TaskState | goals, decisions, risks, next_steps, constraints, open_questions |
| `thru stats --json` | Task metrics | task, responses, candidates_*, canonical_items, per-kind counts |
| `thru handoff --json` | Full handoff | objective, decisions, risks, next_steps, open_questions, constraints, relevant_anchors |
| `thru handoff --delta --json` | Delta handoff | objective, new_decisions, new_risks, new_actions, still_open_questions, relevant_anchors |
| `thru export --json` | Full export (alias of handoff) | Same as handoff --json |
| `thru export --delta --json` | Delta export for switching tools | Same as handoff --delta --json |
| `thru reasoning --json` | Reasoning graph | objective, links, open_questions, graph (nodes, edges) |
| `thru reasoning --delta --json` | Reasoning delta | new_decisions, new_risks, new_actions, new_questions, new_relations |
| `thru updates --json` | Recent deltas | schema_version, task, updates (category, source, detail) |
| `thru continue --json` | Continuation summary | objective, recent_updates, next_steps, next_model_bullets |
| `thru continue --delta --json` | Continuation delta | delta_mode, baseline_snapshot, recent_updates |
| `thru diff --json` | Diff vs snapshot | schema_version, task, baseline_snapshot, kinds (added/removed) |
| `thru qa-report --json` | Quality metrics | handoff_token_estimate, candidate_stats, bench_flow |

## Exit codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Runtime/usage error |
| 2 | Schema version mismatch (use `--schema-version` to gate) |

## Example workflow 1: Multi-model handoff loop

Agent orchestrates Claude → GPT → Cursor. Each model gets context from thru.

```bash
# 1. Initialize task
thru init oauth-flow
thru add goal "Implement OAuth PKCE for public clients"

# 2. Get handoff for Claude, run Claude externally, ingest response
thru handoff --json > /tmp/handoff.json
# ... call Claude API with handoff context, save response to /tmp/claude.txt ...
thru ingest /tmp/claude.txt --source claude

# 3. Get delta handoff for GPT (only what changed)
thru handoff --delta --json > /tmp/delta.json
# ... call GPT with delta context, save response ...
thru ingest /tmp/gpt.txt --source gpt

# 4. Get continuation summary for Cursor
thru continue --json > /tmp/continue.json
# ... pass to Cursor for code edits ...
```

## Example workflow 2: Read reasoning, build prompt

Agent reads thru state and constructs a custom prompt.

```bash
# Get full reasoning graph
thru reasoning --json

# Example output structure:
# {
#   "schema_version": "1.0",
#   "task": "oauth-flow",
#   "objective": "Implement OAuth PKCE flow for public clients",
#   "links": [
#     {
#       "decision": "Use PKCE for public OAuth clients",
#       "risks": ["Mobile session recovery may regress"],
#       "next_steps": ["Add integration tests for refresh token renewal path"]
#     }
#   ],
#   "open_questions": ["Should refresh tokens rotate on every renewal?"],
#   "graph": { "nodes": [...], "edges": [...] }
# }
```

## Example workflow 3: Ingest from stdin (CI / script)

```bash
# Model output piped directly
echo "Decision: Use feature-flag rollout. Risk: Mobile session recovery." | thru ingest --source claude

# Or from file
thru ingest response.txt --source gpt
```

## Example workflow 4: Schema-gated CI

Fail on unsupported schema versions:

```bash
thru handoff --delta --json --schema-version 1.0 > delta.json || exit 2
thru reasoning --json --schema-version 1.0 > reasoning.json || exit 2
```

## Example: handoff --delta JSON output

```json
{
  "schema_version": "1.0",
  "task": "oauth-flow",
  "objective": "Implement OAuth PKCE flow for public clients",
  "new_decisions": ["Use feature-flag rollout for refresh token rotation"],
  "new_risks": ["Mobile session recovery may regress"],
  "new_actions": ["Add integration tests for renewal path"],
  "still_open_questions": ["Should refresh tokens rotate on every renewal?"],
  "relevant_anchors": ["src/auth/pkce.ts", "src/auth/refresh.ts"]
}
```

## Example: continue --json output

```json
{
  "schema_version": "1.0",
  "task": "oauth-flow",
  "objective": "Implement OAuth PKCE flow for public clients",
  "recent_updates": [...],
  "next_steps": ["Add integration tests for refresh token renewal path"],
  "next_model_bullets": ["Use PKCE for public clients", "Main risk: Mobile session recovery"],
  "delta_mode": false,
  "baseline_snapshot": null
}
```

## Recommended commands for agents

### Read memory

```bash
thru state --json
thru reasoning --json
thru reasoning --delta --json
thru updates --json
thru continue --json
thru continue --delta --json
```

### Write memory

```bash
thru ingest <file> --source <name>
echo "..." | thru ingest --source claude
thru add decision "..."
thru pin <candidate-id>
thru drop <candidate-id>
```

### Export handoff / portable context

```bash
thru handoff --json
thru handoff --delta --json
# Or use export (same semantics, clearer for "switch tools" use case):
thru export --json
thru export --delta --json
```

### Validate / maintain

```bash
thru doctor
thru repair
thru migrate
```

## Repo task memory as local substrate

`thru` works as a **local reasoning-memory substrate** inside a repo. Agents can:

1. **Initialize** — `thru init <task> --profile coding` (detects git repo, enables repo-aware anchors)
2. **Ingest** — `thru ingest <file> --source <name>` or `echo "..." | thru ingest --source claude`
3. **Export** — `thru export --delta --json` for portable context to pass to another tool
4. **Continue** — `thru continue --json` for "what now?" summary

Example: a local coding agent writes summaries into `thru`, and you export the memory to another tool:

```bash
thru ingest agent-summary.txt --source local-agent
thru export --delta --json
```

## Workspace format

Agents can read `.thru/tasks/<task>/state.json` directly. The format is documented in `WORKSPACE_SCHEMA.md`. Prefer CLI for writes to ensure ops.log and consistency.

## Stable vs tunable

- **Stable**: file layout, state schema, JSON contract fields, exit codes
- **Tunable**: heuristic scoring, thresholds, phrase lists, human-readable phrasing
