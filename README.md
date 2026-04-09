# thru

**thru turns AI conversations into portable reasoning memory and shows you what changed, so you can continue across tools without re-explaining everything.**

Local-first. No cloud, no daemon. Extract decisions, risks, and next steps from any model response. Carry that memory between Claude, GPT, Cursor, and more.

Open source under the [MIT License](LICENSE).

> *Your work, your state, your control.*

## The 4-command workflow

This is the core loop. Nothing more.

```bash
thru init oauth-flow
# Ask Claude (or any model) something externally, then:
thru paste claude
thru handoff --delta
```

**What happens:**

1. **`thru init oauth-flow`** — Creates a task workspace. Add a goal: `thru add goal "Build OAuth with PKCE"`.
2. **`thru paste claude`** — Ingest from clipboard. thru extracts decisions, risks, next steps automatically. No manual note-taking.
3. **`thru handoff --delta`** (or **`thru export --delta`**) — Shows what changed since the last handoff/export. Copy into the next model. No re-explaining.

**Output you'll see from `paste`** (clipboard uses `pbpaste` on **macOS**; elsewhere use `thru ingest <file> --source <name>`):

- **Reasoning extracted from …** — Intro line framing automatic extraction
- **New reasoning** — What the model just said (decisions, risks, next steps)
- **Reinforced** — What got stronger (confidence boosted)
- **Promoted to shared task memory** — Now canonical
- **Continue with** — What the next tool should know

**Output you'll see from `handoff --delta`:**

- What changed since the last handoff (added/removed by kind)
- The minimum high-signal context you'd manually reconstruct anyway

## Try it in 30 seconds

Pre-built sample with real state:

```bash
thru demo oauth-flow
thru updates
thru reasoning
thru handoff --delta
```

## Use case: Switch a coding task across Cursor, Claude, and ChatGPT

Set up `thru` once in a repo, work with any AI tool, and export portable reasoning memory whenever you switch.

```bash
thru init oauth-flow --profile coding
thru add goal "Build OAuth with PKCE"
# Use Cursor / Claude / ChatGPT externally...
thru paste cursor
thru paste claude
thru export --delta
```

Paste the output into the next tool. No re-explaining.

- **`thru export`** — Full portable context (alias of `handoff`)
- **`thru export --delta`** — Only what changed since last export (recommended when switching tools)
- **`thru export --delta --copy`** — Copy to clipboard (macOS)

Inside a git repo, `thru init` detects the repo and enables repo-aware anchors for coding handoffs.

## Without thru vs with thru

| Without thru | With thru |
|--------------|-----------|
| Switch tools → re-explain everything | `thru handoff --delta` → paste, done |
| Decisions disappear into chat | Extracted, promoted, carried |
| Messy copy-paste, no structure | Structured reasoning memory |

## Features

- **Local-first** — Everything in `.thru/`. No cloud, no daemon
- **Reasoning-first** — Decisions, risks, next steps, not just chat
- **Delta-first** — `updates`, `handoff --delta` / `export --delta`, `reasoning --delta`, `continue --delta`
- **Export** — `thru export` and `export --delta --json` / `--copy` (macOS) for switching tools
- **Repo-aware init** — Detects git; stores repo metadata; coding handoffs include file anchors
- **Agent-friendly** — `--json` on important commands; see [AGENT_INTEGRATION.md](AGENT_INTEGRATION.md)
- **Evaluation** — `thru eval-fixture <path>` and [eval/](eval/) fixtures for regression checks
- **Deterministic core** — Heuristic harvest only; no LLM calls in the default path

## Quick start (full)

```bash
cargo install --path crates/thru-cli

thru init my-task --profile coding
thru add goal "Build a secure authentication flow"
thru add constraint "No plaintext secrets in client code"
thru state

# Paste model response from clipboard
thru paste claude

# Or ingest from file
thru ingest response.txt --source gpt

# See what changed, hand off to next model
thru handoff --delta
thru reasoning
```

## Commands

### Primary (main workflow)

| Command | Description |
|---------|-------------|
| `thru init <task>` | Create a new task |
| `thru paste <source>` | Ingest from clipboard (hero command) |
| `thru updates` | Show recent reasoning changes |
| `thru handoff [--delta]` | Render handoff (or delta since last handoff) |
| `thru export [--delta] [--copy]` | Export portable context (alias of handoff) |
| `thru reasoning [--delta]` | Show reasoning graph |

### Secondary

| Command | Description |
|---------|-------------|
| `thru state` | Show canonical task state |
| `thru continue [--delta]` | "What now?" summary |
| `thru snapshot [--save]` | Export or persist state |
| `thru diff [--last N]` | Compare vs snapshot |

### All commands

| Command | Description |
|---------|-------------|
| `thru demo <scenario>` | Create sample workspace (e.g. oauth-flow) |
| `thru init <task> [--profile <name>]` | Create a new task workspace |
| `thru state` | Show canonical task state |
| `thru status` | Show active task profile and memory counts |
| `thru tasks` | List all tasks |
| `thru switch <task>` | Switch active task |
| `thru use <task>` | Alias of switch |
| `thru stats` | Show detailed task metrics by memory type |
| `thru add goal "..."` | Add built-in state item (also: constraint, decision, question, next, risk) |
| `thru add type <kind> "..."` | Add custom typed state item |
| `thru log` | Show operation history |
| `thru timeline [--last N]` | Show human-readable task event timeline |
| `thru updates [--last N] [--json] [--schema-version <ver>]` | Show recent reasoning/memory deltas from ingest/promotion in text or JSON |
| `thru continue [--json] [--schema-version <ver>] [--delta] [--against <path>]` | Show continuation summary (or delta since chosen/latest snapshot) in text or JSON |
| `thru reasoning [--json] [--delta] [--schema-version <ver>]` | Show reasoning graph (or delta since last handoff) |
| `thru eval-fixture <path>` | Run evaluation fixture replay |
| `thru bench-flow` | Run local first-value benchmark and print UX metrics |
| `thru qa-report [--json]` | Emit consolidated quality/trust report for CI and local review |
| `thru ingest [file] --source <name>` | Import model response from file or stdin, then harvest/promote locally |
| `thru capture <source>` | Interactive paste/type capture and ingest |
| `thru paste [--source <name>]` | Clipboard ingestion shortcut (macOS `pbpaste`) |
| `thru quick <source>` | One-shot loop: show handoff, then capture and ingest response |
| `thru candidates` | Show harvested candidate memory |
| `thru explain <id>` | Explain provenance/details for a state item or candidate |
| `thru responses [--last N]` | Show imported response history |
| `thru pin <id>` | Promote a candidate to canonical state |
| `thru drop <id>` | Reject a candidate |
| `thru doctor` | Validate workspace/task integrity and storage health |
| `thru repair` | Rebuild missing task artifacts and normalize persisted anchors |
| `thru migrate [--to 1]` | Rewrite task states to supported schema version |
| `thru snapshot` | Export current state as portable JSON |
| `thru snapshot --save` | Persist snapshot under `.thru/tasks/<task>/snapshots/` and print state JSON |
| `thru handoff [--target ...] [--style ...] [--delta] [--json]` | Render handoff frame (or delta, optionally JSON) |
| `thru export [--delta] [--copy] [--json]` | Export portable context for switching tools |
| `thru render [--target ...] [--style ...] [--delta]` | Compatibility alias of handoff |
| `thru handoff --minimal` | Emit compact minimal frame for small context windows |
| `thru diff [--last N] [--against <path>] [--json]` | Compare current state against a saved snapshot (human or JSON output) |

`thru diff --json` includes a stable `schema_version` field so CI/scripts can enforce payload compatibility.
See `docs/diff-json-schema.md` for the full JSON contract and compatibility policy.
`thru reasoning --json` also includes a stable schema contract for reasoning links (`docs/reasoning-json-schema.md`).
`thru updates --json` includes a stable schema contract for delta feeds (`docs/updates-json-schema.md`).
`thru continue --json` includes a stable schema contract for continuation summaries (`docs/continue-json-schema.md`).
For strict reasoning schema gating, use `thru reasoning --json --schema-version 1.0`.
For strict updates schema gating, use `thru updates --json --schema-version 1.0`.
For strict continue schema gating, use `thru continue --json --schema-version 1.0`.
For strict CI gating, use `thru diff --json --schema-version 1.0` to fail on unsupported versions.
Exit codes: `0` success, `2` schema mismatch, `1` other errors.
Storage reliability guarantees (workspace lock + atomic writes): `docs/reliability.md`.
UX quality targets and benchmark interpretation: `docs/ux-metrics.md`.

**Documentation**

- [PRODUCT_SPEC.md](PRODUCT_SPEC.md) — Product behavior and contracts (overview)
- [THRU_SPEC.md](THRU_SPEC.md) — Stable standard
- [WORKSPACE_SCHEMA.md](WORKSPACE_SCHEMA.md) — Persisted artifacts
- [CLI_REFERENCE.md](CLI_REFERENCE.md) — CLI reference
- [DEFAULT_PIPELINE.md](DEFAULT_PIPELINE.md) — Default ingest/heuristic policy (non-normative)
- [ARCHITECTURE.md](ARCHITECTURE.md) — Crate layout and data flow
- [AGENT_INTEGRATION.md](AGENT_INTEGRATION.md) — Automation and JSON
- [eval/README.md](eval/README.md) — Release evaluation fixtures

Supported render styles:

- `compact` (default fallback)
- `coding`
- `research`
- `planning`

## How it works

1. **Render handoff** with `thru handoff` / `thru render`
2. **Paste into any model/tool** outside of thru
3. **Import response** with `thru ingest` (file or stdin)
4. **thru harvests reasoning artifacts locally** -- segments response, scores cues, emits candidates
5. **Candidates promote** -- high-confidence/reinforced items move to canonical state
6. **Switch freely** — next `handoff` or `export` carries updated task memory

## Workspace layout

```
.thru/
  config.toml
  profiles/
    coding.toml
    research.toml
    planning.toml
  tasks/
    oauth-flow/
      meta.json
      state.json
      config.toml
      ops.log
      candidates.jsonl
      handoff-marker.json   # baseline for --delta
      responses/
        000001.json
      snapshots/
        *.json
```

## Config layering and profile examples

Effective engine config is merged in this order:

1. `~/.config/thru/config.toml`
2. `.thru/config.toml`
3. `.thru/tasks/<task>/config.toml`
4. `.thru/profiles/<profile>.toml`

Example global config (`~/.config/thru/config.toml`):

```toml
profile = "coding"

[harvest]
min_confidence = 0.58

[render]
style = "coding"
```

Example workspace config (`.thru/config.toml`):

```toml
default_profile = "coding"

[engine]
profile = "coding"

[engine.harvest]
min_confidence = 0.62

[engine.render]
style = "coding"
```

Example task override (`.thru/tasks/oauth-flow/config.toml`):

```toml
profile = "planning"

[harvest]
min_confidence = 0.72

[render]
style = "planning"
```

Starter profile definitions are in `examples/profiles/`:

- `examples/profiles/coding.toml`
- `examples/profiles/research.toml`
- `examples/profiles/planning.toml`

## Product boundary

- `thru` does not call model APIs directly in the primary workflow.
- `thru` stores, harvests, promotes, and renders task memory locally.
- Model choice remains fully external (Claude, GPT, Gemini, Cursor, local LLMs, etc.).

## Build and development

- **Rust**: stable toolchain (1.75+)
- **Build**: `cargo build`
- **Test**: `cargo test`
- **Lint**: `cargo fmt --check && cargo clippy --all-targets -- -D warnings`

See [CONTRIBUTING.md](CONTRIBUTING.md) for full setup and contribution flow.

## License

[MIT](LICENSE)
