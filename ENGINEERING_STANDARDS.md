# Engineering Standards

This document defines the technical standards for thru. All contributors should follow these practices.

## Engineering doctrine

- **Small core, powerful edges** -- Core types and store stay tiny; harvesting and providers are separate
- **Local-first** -- All state on disk in .thru/, no mandatory cloud or daemon
- **Deterministic by default** -- No hidden network in core/store; provider calls are explicit and optional
- **Readable code over clever code** -- Explicit types, clear invariants
- **Passive over manual** -- State builds from normal interactions, not forced bookkeeping
- **Trust and portability** -- No mandatory telemetry, no vendor lock-in

## Deterministic design rules

- **No hidden network** -- thru-core and thru-store perform zero network I/O
- **No provider calls in core** -- LLM calls only happen in thru-provider, triggered by explicit CLI commands
- **No global mutable state** -- Pass context explicitly; no hidden singletons
- **Reproducible builds** -- No build-time non-determinism
- **Heuristics are local** -- Harvesting uses local cue-word rules, not remote AI calls

## Dependency policies

- **Minimal dependencies** -- Prefer standard library; add crates only when justified
- **Mature libraries** -- Prefer widely used, well-maintained crates
- **Pin in Cargo.lock** -- Committed lock file for reproducible builds
- **Dependabot** -- Enabled for Cargo and GitHub Actions

## Logging and telemetry policy

- **No telemetry in core** -- Core library must not phone home or collect analytics
- **No mandatory logging** -- Logging is optional; no hidden log sinks
- **Never log sensitive payloads** -- No raw API keys, response content, or tokens by default
- **Opt-in only** -- Future app layers may offer opt-in analytics; must be documented and off by default

## API stability rules

- **Public API is stable** -- Breaking changes require major version bump
- **Deprecation before removal** -- Deprecate with migration path
- **Semver** -- Follow semver.org
- **Extension points are versioned** -- New candidate kinds, providers use clear registration

## Code style

### Prefer boring, explicit code

- Explicit types, explicit errors, explicit ownership
- Small functions, predictable control flow
- Clear invariants documented in comments

### Linting

- `cargo fmt` -- Required
- `cargo clippy --all-targets -- -D warnings` -- Must pass
- Deny common footguns; no undocumented `unsafe`
- Ideally zero `unsafe`

### Documentation

- **Every public type, function, and trait** must have doc comments
- Required for: state types, candidate types, operation types, store interface, provider interface
- Readability over compression

## Testing

### Layers

1. **Unit tests** -- Harvesting, scoring, promotion, segmentation
2. **Integration tests** -- CLI end-to-end: init, add, state, log, snapshot, render
3. **Property tests** -- Promotion determinism, reinforcement behavior (future)
4. **Fuzzing** -- Segmentation parser (future)

## Security

- No hidden telemetry in core
- API keys from environment variables only, never stored in .thru/
- No automatic remote fetches
- See SECURITY.md

## Release discipline

- Semver
- Release notes for every release
- Migration notes for breaking changes
- See RELEASING.md
