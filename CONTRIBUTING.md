# Contributing to thru

Thank you for your interest in contributing to thru. This document explains how to get started.

## Project philosophy

thru is a **local-first shared-state runtime for AI work**. The bar is:

- **Easy to trust** -- No hidden behavior, no mandatory telemetry, local-first
- **Easy to integrate** -- Small surface, optional features, clear types
- **Easy to maintain** -- Explicit code, strict tests, documented invariants
- **Easy to contribute to** -- Clear extension points, modular crates
- **Hard to misuse** -- Typed state, explicit operations, clear errors

## Types of contributions

| Type | Where | Process |
|------|-------|---------|
| **Core types** | thru-core | Issue -> code PR -> tests -> review |
| **Store/workspace** | thru-store | Issue -> code PR -> tests -> review |
| **Harvesting** | thru-harvest | Issue -> code PR -> tests -> review |
| **Providers** | thru-provider | Issue -> code PR -> tests -> review |
| **CLI** | thru-cli | Issue -> code PR -> tests -> review |
| **Docs** | README, guides | PR (can be direct for small fixes) |
| **Bug reports** | Issues | Use bug template |
| **Feature requests** | Issues | Use feature template |

## Quick start

```bash
git clone https://github.com/thru-protocol/thru
cd thru
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
```

## Development workflow

1. Create a feature branch
2. Make changes
3. Run `cargo fmt` and `cargo clippy --all-targets -- -D warnings`
4. Run `cargo test`
5. Open a PR with a clear description

## Extension points

- **New candidate kind** -- Add variant to `CandidateKind` in thru-core, add cue words in thru-harvest/src/score.rs
- **New provider** -- Add module in thru-provider, register in the `ask()` dispatcher
- **Custom promotion rules** -- Modify thresholds in thru-harvest/src/promote.rs
- **New CLI command** -- Add to thru-cli/src/main.rs and thru-cli/src/commands.rs

## Code standards

See [ENGINEERING_STANDARDS.md](ENGINEERING_STANDARDS.md) for full details.

Key points:
- `cargo fmt` required
- `cargo clippy -- -D warnings` must pass
- Public types and functions need doc comments
- No `unsafe` unless proven necessary
- No telemetry in core crates

## Commit messages

Use clear, descriptive commit messages. Examples:
- `add streaming response support to thru-provider`
- `fix candidate deduplication in promotion engine`
- `update README with new branching commands`
