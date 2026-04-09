# Default Pipeline (Reference Behavior)

This document defines the default `thru` pipeline behavior implemented by the reference CLI.

It is intentionally separate from `THRU_SPEC.md` because these defaults may evolve without changing the standard model.

## Ingest pipeline

1. read response input
2. persist response record
2a. skip duplicate response imports via response hash check
3. append response-ingested operation
4. segment response text
5. classify candidate kinds via deterministic cue scoring
6. apply negative filtering
7. enrich anchors
8. reinforce similar active candidates
9. persist new candidates
10. auto-promote high-signal candidates to canonical state
11. print reasoning delta summary (new/reinforced/promoted)

## Candidate scoring

Default scoring uses:

- cue-word matches by context type
- structural boosts (e.g., bullet/heading)
- section-hint bonus (`Decision:`, `Risk:`, etc.)
- minimum confidence threshold (configurable)

## Reinforcement

Default reinforcement applies text normalization and overlap comparison to detect semantically similar findings, then boosts confidence.

## Promotion defaults

Default policy promotes by per-kind confidence thresholds and may expire low-signal stale candidates.

These thresholds are implementation defaults, not part of the core standard.

## Delta-oriented outputs

Default CLI surfaces memory evolution via:

- ingest reasoning update summary
- `thru updates`
- `thru handoff --delta`
- `thru continue`
