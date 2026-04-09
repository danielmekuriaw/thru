# thru Product Specification

A comprehensive specification of the thru product: vision, behavior, architecture, and contracts.

---

## 1. Product Vision

### 1.1 Core Promise

> **thru turns AI conversations into portable reasoning memory and shows you what changed, so you can continue across tools without re-explaining everything.**

### 1.2 Three Identities

| Identity | Description |
|----------|-------------|
| **Product** | Reasoning continuity across tools; no re-explaining; visible deltas; portable memory |
| **Engine** | Local-first CLI reasoning engine; task memory system; deterministic state builder |
| **Ecosystem** | Agent-friendly substrate; stable workspace format; machine-readable contracts; pluggable policies |

### 1.3 Killer Use Case

**Repo-centered context portability**

Set up `thru` once in a repo, work with Cursor / Claude / ChatGPT / agents, and export portable reasoning memory whenever you switch tools. No re-explaining.

**Complex software task across multiple AI tools**

A developer works on a real implementation or refactor across:
- Claude for architecture
- GPT for debugging / alternate angle
- Cursor for code edits
- Gemini for edge cases

**Pain without thru:**
- Decisions disappear
- Risks disappear
- "What we already figured out" disappears
- The next tool starts dumb

**thru solves:** Extract, promote, and carry reasoning artifacts so each tool continues from shared memory.

### 1.4 Core Principles

1. **Local-first** — Everything works offline, on disk, no daemon
2. **Deterministic by default** — No hidden LLM extraction, no opaque behavior in core
3. **Reasoning-first** — Main unit is reasoning artifacts and their evolution, not chat
4. **Delta-first UX** — Product answers "what changed?" before anything else
5. **Agent-friendly** — Every important operation: CLI, `--json`, library API, stable workspace
6. **Composable** — Custom context types, swappable policies, buildable wrappers
7. **Lightweight** — Small footprint, fast startup, no heavyweight runtime

---

## 2. User-Facing Behavior

### 2.1 Primary Commands (Main Workflow)

| Command | Purpose |
|---------|---------|
| `thru init <task>` | Create a new task workspace |
| `thru paste <source>` | Ingest from clipboard (hero command) |
| `thru updates` | Show recent reasoning changes |
| `thru handoff [--delta]` | Render handoff (or delta since last handoff) |
| `thru export [--delta] [--copy]` | Export portable context (alias of handoff; use when switching tools) |
| `thru reasoning [--delta]` | Show reasoning graph |

### 2.2 Secondary Commands

| Command | Purpose |
|---------|---------|
| `thru state` | Show canonical task state |
| `thru continue [--delta]` | "What now?" summary |
| `thru snapshot [--save]` | Export or persist state |
| `thru diff [--last N]` | Compare vs snapshot |

### 2.3 Advanced Commands

| Command | Purpose |
|---------|---------|
| `thru demo <scenario>` | Create sample workspace (e.g. oauth-flow) |
| `thru candidates [--ids]` | Show harvested candidates (IDs for pin/drop) |
| `thru explain <id>` | Provenance for state item or candidate |
| `thru ingest [file] --source <name>` | Import from file or stdin |
| `thru capture <source>` | Interactive paste/type and ingest |
| `thru quick <source>` | Show handoff, then capture and ingest |
| `thru add goal\|constraint\|decision\|... "..."` | Add state item directly |
| `thru pin <id>` / `thru drop <id>` | Promote or reject candidate |
| `thru doctor` / `thru repair` / `thru migrate` | Validate, repair, migrate |
| `thru bench-flow` / `thru qa-report` | Quality metrics |

### 2.4 The Four Questions thru Answers

1. **What did we just learn?** — `thru paste` output (New reasoning, Reinforced, Promoted, Continue with)
2. **What changed in the task understanding?** — `thru updates`, `thru handoff --delta`
3. **What does the next tool need to know now?** — `thru handoff --delta`, `thru continue`
4. **What is the current solution logic?** — `thru reasoning`

---

## 3. Key User Experiences

### 3.1 `thru paste` (Hero Experience)

When a user runs `thru paste claude`, output is structured in four sections:

**Section 1 — New reasoning**
```
New reasoning
+ Decision: Use feature-flag rollout for refresh token rotation
+ Risk: Mobile session recovery may regress
+ Next step: Add integration tests for renewal path
```

**Section 2 — Reinforced**
```
Reinforced
~ Decision: Use PKCE for public OAuth clients
  confidence 0.74 → 0.94
```

**Section 3 — Promoted to shared task memory**
```
Promoted to shared task memory
+ Decision: Use PKCE for public OAuth clients
+ Risk: Mobile session recovery may regress
```

**Section 4 — Continue with**
```
Continue with
- Use PKCE for public clients
- Main risk: Mobile session recovery
- Next action: Implement refresh handler and tests
```

**Duplicate handling:** If response was already imported: "Looks like this response was already imported. No new reasoning changes detected."

### 3.2 `thru handoff --delta`

Shows what changed since the **last handoff baseline** (not just latest snapshot). Handoff baseline is recorded when `thru handoff` or `thru handoff --delta` runs.

Output structure:
```
What changed since the last handoff:

Baseline: `.thru/tasks/<task>/snapshots/<timestamp>.json`

goal:
+ Goal added after baseline

decision:
+ Use feature-flag rollout
...
```

### 3.3 `thru reasoning`

**Full mode** — Tree-style reasoning graph:
```
Objective
└─ Goal: Implement OAuth PKCE flow

Supported by decisions
├─ Decision: Use PKCE for public clients
│  ├─ Introduces risk: token leakage if stored client-side
│  └─ Drives action: implement refresh token handler
└─ Decision: Use feature-flag rollout for rotation
   ├─ Introduces risk: mobile session recovery regression
   └─ Drives action: add integration tests for renewal path

Open questions
- Should refresh tokens rotate on every renewal?
```

**Delta mode** (`thru reasoning --delta`):
```
Reasoning changes since last handoff

+ Decision: Use feature-flag rollout for token rotation
+ Risk: Mobile session recovery regression
+ Action: Add integration tests

New relations
+ Decision -> introduces_risk -> Mobile session recovery regression
+ Decision -> drives_action -> Add integration tests
```

### 3.4 `thru continue`

Structured as the "what now?" command:

```
Current objective
Implement OAuth PKCE flow

What changed recently
- Feature-flag rollout is now the leading approach
- Main new risk is mobile session recovery

What is currently important
- Keep secrets out of client code
- Preserve public-client compatibility

What to do next
- Implement refresh handler
- Add integration tests

What the next model should know
- Current preferred approach is feature-flag rollout
- Main unresolved question is token rotation policy
```

### 3.5 Handoff Text Structure

Full handoff uses sharp, minimal structure:

```
Task
oauth-flow

Current objective
Implement OAuth PKCE flow for public clients

What is already decided
- Use PKCE for public OAuth clients

Main risks / constraints
- Mobile session recovery may regress

What to do next
- Add integration tests for refresh token renewal path

What changed recently
- decision: Use PKCE for public clients (strong)

Relevant files / anchors
- `src/auth/pkce.ts`
- `src/auth/refresh.ts`
```

---

## 4. Domain Model

### 4.1 Core Concepts

| Concept | Description |
|---------|-------------|
| **Task** | Named unit of work with isolated memory |
| **Canonical state** | Accepted/shared understanding: goals, decisions, risks, next steps, etc. |
| **Candidate** | Provisional reasoning artifact extracted from imported responses |
| **Response record** | Immutable imported external text with metadata |
| **Operation log** | Append-only event stream describing task evolution |
| **Anchor** | Reference to repository context (path, symbol) |
| **Handoff baseline** | Snapshot recorded when handoff is produced; used for delta semantics |

### 4.2 Candidate Lifecycle

| Status | Meaning |
|--------|---------|
| `new` | Just harvested |
| `reinforced` | Matched similar existing candidate; confidence boosted |
| `promoted` | Moved to canonical state |
| `rejected` | Explicitly dropped |
| `expired` | Stale, low-confidence after many responses |

### 4.3 Confidence Classes (UX)

| Class | Confidence range | UX language |
|-------|------------------|-------------|
| `strong` | ≥ 0.85 | Promoted, high certainty |
| `tentative` | 0.5 – 0.85 | Under consideration |
| `weak` | < 0.5 | Low signal, may be ignored |

Raw candidate IDs are hidden in default output; use `thru candidates --ids` for pin/drop/explain.

### 4.4 Reasoning Graph Edges

| Relation | Meaning |
|----------|---------|
| `supports` | Decision supports goal |
| `refines` | Decision/next_step refines goal/decision (lexical overlap ≥ 0.2) |
| `introduces_risk` | Decision introduces risk |
| `drives_action` | Decision drives next step |
| `open_question` | Question linked to goal |

---

## 5. Workspace Schema

### 5.1 Layout

```
.thru/
  config.toml              # Active task, default profile, engine config
  .lock                    # Single-writer lock (ephemeral)
  profiles/
    <profile>.toml         # Profile-specific harvest/render config
  tasks/
    <task>/
      meta.json            # Task metadata (name, status, profile, timestamps)
      state.json           # Canonical task state
      config.toml          # Task-level overrides
      ops.log              # Append-only JSONL operation log
      candidates.jsonl    # Harvested candidates
      responses/           # Imported response records
        *.json
      snapshots/           # Saved state snapshots
        *.json
      handoff-marker.json  # Last handoff baseline (timestamp, snapshot path, target)
```

### 5.2 State Schema (`state.json`)

- `schema_version` (number)
- `task` (string)
- `goals`, `constraints`, `decisions`, `open_questions`, `next_steps`, `risks` (arrays of StateItem)
- `custom_items` (map of kind → array of StateItem)
- `repo_anchors` (array of strings)

**StateItem:** `id`, `text`, `sources`, `repo_anchors`, `promoted_at`

### 5.3 Handoff Marker (`handoff-marker.json`)

- `timestamp`
- `task`
- `snapshot_path` — Path to snapshot used as baseline
- `target` — Handoff target (e.g. generic, claude)

### 5.4 Config Layering

Effective config merges (later overrides earlier):

1. Global: `~/.config/thru/config.toml`
2. Workspace: `.thru/config.toml`
3. Task: `.thru/tasks/<task>/config.toml`
4. Profile: `.thru/profiles/<profile>.toml`

**Harvest config:** `min_confidence`, `max_findings_per_ingest`  
**Render config:** `style` (compact, coding, research, planning)

---

## 6. Machine-Readable Contracts

### 6.1 JSON Outputs

| Command | Schema version | Key fields |
|---------|----------------|------------|
| `thru state --json` | (raw state) | Full TaskState |
| `thru stats --json` | (ad hoc) | task, responses, candidates_*, canonical_items, per-kind counts |
| `thru handoff --json` | 1.0 | objective, decisions, risks, next_steps, open_questions, constraints, relevant_anchors |
| `thru handoff --delta --json` | 1.0 | objective, new_decisions, new_risks, new_actions, still_open_questions, relevant_anchors |
| `thru diff --json` | 1.0 | schema_version, task, baseline_snapshot, kinds (added/removed) |
| `thru updates --json` | 1.0 | schema_version, task, updates (category, source, detail) |
| `thru continue --json` | 1.0 | objective, recent_updates, next_steps, next_model_bullets, delta_mode, baseline_snapshot |
| `thru reasoning --json` | 1.0 | objective, links, open_questions, graph (nodes, edges) |
| `thru reasoning --delta --json` | 1.0 | new_decisions, new_risks, new_actions, new_questions, new_relations |
| `thru qa-report --json` | 1.0 | handoff_token_estimate, candidate_stats, bench_flow, etc. |

### 6.2 Schema Gating

Use `--schema-version 1.0` with `--json` to fail on unsupported versions (exit code 2).

### 6.3 Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Runtime/usage error |
| 2 | Schema version mismatch |

---

## 7. Ingest Pipeline

### 7.1 Flow

1. Read response input (file or stdin)
2. Compute response hash; skip if duplicate
3. Persist response record to `responses/`
4. Append `response_ingested` operation
5. Segment response text (paragraphs, bullets; skip code blocks)
6. Classify candidate kinds via cue-word scoring
7. Apply negative filtering
8. Reinforce similar active candidates (boost confidence)
9. Persist new candidates
10. Auto-promote high-confidence candidates to canonical state
11. Print reasoning delta summary (four sections)

### 7.2 Harvest Config

- **min_confidence** — Minimum score for candidate extraction (default ~0.3)
- **max_findings_per_ingest** — Cap on findings surfaced in paste output (default 8; coding profile: 6)

### 7.3 Promotion Defaults (Tunable)

- Decision: ≥ 0.90
- Constraint/Risk: ≥ 0.85
- Goal/Question/Next step: ≥ 0.88
- Reinforcement across 2+ responses can trigger promotion

---

## 8. Delta Semantics

### 8.1 Handoff Baseline

When `thru handoff` or `thru handoff --delta` runs:

1. Save current state as snapshot
2. Write `handoff-marker.json` with snapshot path

`thru handoff --delta` and `thru continue --delta` use the handoff marker baseline when available; otherwise fall back to latest snapshot.

### 8.2 Delta Scope

- **handoff --delta** — Diff current state vs handoff baseline
- **continue --delta** — Continuation summary scoped to changes since baseline
- **reasoning --delta** — New reasoning nodes/edges since baseline

---

## 9. Reliability

### 9.1 Single-Writer Lock

- Lock file: `.thru/.lock`
- Mutating commands acquire before writes
- Lock released on process exit

### 9.2 Atomic Writes

Critical files: write to temp, flush, sync, atomic rename.

### 9.3 Covered Operations

- init, switch, add, ingest, pin, drop, snapshot --save, demo

---

## 10. Stable vs Tunable

| Area | Stable (contract-safe) | Tunable (implementation) |
|------|------------------------|---------------------------|
| Workspace structure | `.thru/` layout, artifact classes | Optional future files |
| Persisted schemas | Field meanings for state, candidates, responses, ops, meta | Additive fields |
| Candidate lifecycle | Status semantics | Transition heuristics |
| JSON contracts | schema_version, documented payloads | Optional fields, phrasing |
| Exit codes | 0, 1, 2 | Error message wording |
| Delta baseline | handoff marker, `--against` | Presentation formatting |
| Context model | Built-in + custom types | Extraction/promotion behavior |

---

## 11. Profiles

| Profile | Use case | Harvest | Render |
|---------|----------|---------|--------|
| coding | Editor, coding-agent workflows | min_confidence 0.65, max_findings 6 | coding |
| research | Literature, analysis | min_confidence 0.72 | research |
| planning | Action planning | — | planning |
| compact | Default fallback | — | compact |

---

## 12. Extension Points

- **Custom context types** — `thru add type <kind> "..."`; register in ContextTypeRegistry
- **Promotion policy** — Implement `PromotionPolicy` trait
- **Segmenter / classifier / anchor provider** — Pipeline stage implementations
- **Render styles** — Extend style mapping for handoff/continue

---

## 13. References

- `PRODUCT_SPEC.md` — This document (product overview)
- `THRU_SPEC.md` — Core standard (stable)
- `WORKSPACE_SCHEMA.md` — Persisted artifact schemas
- `CLI_REFERENCE.md` — Command reference
- `DEFAULT_PIPELINE.md` — Ingest/heuristic defaults
- `AGENT_INTEGRATION.md` — Agent/automation guide
- `docs/reliability.md` — Lock and atomic-write guarantees
