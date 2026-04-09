# Roadmap

Implementation roadmap for thru, the local-first AI work state engine.

## Current status: v0.1 (foundation)

- [x] Core types: TaskState, Candidate, Operation, ResponseRecord
- [x] Workspace management: .thru/ directory, task CRUD, state I/O
- [x] Append-only operations log
- [x] CLI commands: init, state, tasks, switch, add, log, snapshot, render, handoff, ingest
- [x] Local ingest flow: import response -> harvest -> promote -> update state
- [x] Passive harvesting: segmentation, cue-word scoring, candidate extraction
- [x] Promotion engine: confidence thresholds, reinforcement, expiration
- [x] Candidate management: candidates, pin, drop
- [x] Integration tests (19 tests)
- [x] Updated docs: README, ARCHITECTURE, ROADMAP

## v0.2: Polish and usability

- [ ] Better ingest UX (explicit stdin mode, source presets)
- [ ] Task branching (`thru branch approach-a`)
- [ ] Task diff (`thru diff <snapshot1> <snapshot2>`)
- [ ] Better candidate deduplication (semantic similarity)
- [ ] Configurable promotion thresholds via config.toml
- [ ] `thru remove <item-id>` to remove items from canonical state
- [ ] Colored terminal output
- [ ] Deprecate/detach provider adapters from primary architecture docs

## v0.3: Advanced state management

- [ ] State snapshots with content-addressing (hash-based IDs)
- [ ] Snapshot history and rollback
- [ ] Branch merge with conflict detection
- [ ] Dual-memory model (stable memory vs working memory)
- [ ] Repo anchor detection from model responses
- [ ] State versioning and migration

## v0.4: Ecosystem

- [ ] `thru-extract` optional binary for AI-powered summarization
- [ ] Connector specification for tool integrations
- [ ] Local TUI dashboard
- [ ] WASM build for browser embedding
- [ ] Plugin system for custom harvesters and promoters

## Future

- [ ] Signed snapshots for verifiable provenance
- [ ] Distributed state sync (optional, opt-in)
- [ ] VS Code / Cursor extension
- [ ] Browser extension for chat export
- [ ] SDK for building on top of thru state engine
