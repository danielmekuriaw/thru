# Architecture

This document describes how thru is structured internally.

## Design principles

- **Local-first** -- All state lives on disk in `.thru/`, no cloud required
- **Append-only** -- Operations log gives history, auditability, and rollback potential
- **Passive harvesting** -- State builds from normal model responses, not forced structure
- **Agent-agnostic** -- Any model or human can read/write the same shared state
- **Small core** -- Minimal dependencies, deterministic behavior, no hidden network I/O

## Crate structure

```
thru/
  crates/
    thru-core/       # Shared types: TaskState, Candidate, Operation, ResponseRecord
    thru-store/      # Workspace management (.thru/), state I/O, logs, responses
    thru-harvest/    # Response segmentation, cue-word scoring, candidate extraction
    thru-cli/        # Local CLI commands, ingest + handoff rendering
```

## Data flow

```
User: thru handoff --target generic
  |
  v
CLI loads canonical task state from .thru/tasks/<task>/state.json and renders handoff text
  |
  v
User pastes handoff into model/tool outside thru
  |
  v
User imports response via: thru ingest <file>|stdin --source <name>
  |
  v
Save imported response -> .thru/tasks/<task>/responses/
  |
  v
Harvest: segment response -> cue-word score -> extract candidate items
  |
  v
Reinforce: check if candidate matches existing candidates (boost confidence)
  |
  v
Promote: auto-promote high-confidence candidates to canonical state
  |
  v
State updated. Next handoff gets richer context.
```

## thru-core types

| Type | Description |
|------|-------------|
| `TaskState` | Canonical shared memory: goals, constraints, decisions, questions, next steps, risks |
| `StateItem` | A single item in canonical state with ID, text, sources, timestamps |
| `Candidate` | A harvested memory item with kind, confidence, source, status |
| `ContextType` | typed context label (goal, decision, risk, custom types, etc.) |
| `CandidateStatus` | new, reinforced, promoted, rejected, expired |
| `Operation` | An entry in the append-only operations log |
| `OpKind` | TaskCreated, GoalAdded, ResponseIngested, CandidatePromoted, etc. |
| `ResponseRecord` | Imported response record with source + text (+ optional metadata) |

## thru-store workspace

The `.thru/` directory is the workspace root. It contains:

- `config.toml` -- Active task + default profile + engine config
- `tasks/<name>/meta.json` -- Task metadata (name, created_at)
- `tasks/<name>/state.json` -- Canonical task state
- `tasks/<name>/ops.log` -- Append-only JSONL operations log
- `tasks/<name>/candidates.jsonl` -- Harvested candidate items
- `tasks/<name>/responses/` -- Imported responses from external tools/models

Workspace discovery walks up from CWD looking for `.thru/`.

## thru-harvest pipeline

```
Response text
  -> Segment (paragraphs, bullets, numbered items, headings; skip code blocks)
  -> Cue-word score (match against type-specific cue phrases)
  -> Normalize (trim, dedupe, cap length, assign confidence 0.0-1.0)
  -> Candidate items
```

### Cue-word categories

- **Decision**: "we should", "recommended", "best approach", "i recommend"
- **Constraint**: "must", "cannot", "avoid", "should not", "never"
- **Question**: ends with `?`, "should we", "unclear whether"
- **Next step**: "next step", "implement", "add tests", "follow up"
- **Risk**: "risk", "could break", "watch out", "regression", "caveat"
- **Goal**: "goal is", "objective", "aim to", "we want to"

### Promotion rules

- Confidence > 0.90 for decisions -> auto-promote
- Confidence > 0.85 for constraints/risks -> auto-promote
- Same item reinforced across 2+ responses -> promote
- Low-confidence items after 10+ responses -> expire

## Extension points

- **New context type**: Register in `ContextTypeRegistry` and ingest/promote policies
- **New pipeline stage impls**: register segmenter/classifier/anchor provider/promotion policy
- **Custom promotion rules**: implement `PromotionPolicy`
- **Custom rendering**: register renderer and/or extend style mapping

## Invariants

- State is always persisted to disk after mutation
- Operations log is append-only (never rewritten)
- Candidates track provenance (source response ID)
- Primary runtime path is local-only and deterministic
- Workspace lock + atomic write guarantees are documented in `docs/reliability.md`
