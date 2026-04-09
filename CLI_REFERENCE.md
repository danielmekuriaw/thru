# CLI Reference

This document describes the current `thru` CLI command surface (reference implementation).

## Workspace and task

- `thru init <task> [--profile <name>]`
- `thru tasks`
- `thru switch <task>`
- `thru use <task>`
- `thru status`
- `thru doctor`
- `thru repair`
- `thru migrate [--to 1]`

## Canonical state editing

- `thru state`
- `thru add goal|constraint|decision|question|next|risk "..."`
- `thru add type <kind> "..."`

## Ingestion and delta flow

- `thru ingest [file] --source <name>`
- `thru paste [--source <name>]`
- `thru capture <source>`
- `thru quick <source> [--target ...] [--style ...] [--minimal]`
- `thru updates [--last N] [--json] [--schema-version <ver>]`

## Reasoning and review

- `thru continue [--json] [--schema-version <ver>] [--delta] [--against <path>]`
- `thru reasoning [--json] [--delta] [--schema-version <ver>]`
- `thru candidates`
- `thru explain <id>`
- `thru responses [--last N]`
- `thru log [--last N]`
- `thru timeline [--last N]`
- `thru stats`

## Handoff and diffs

- `thru handoff [--target ...] [--style ...] [--minimal] [--delta] [--json]`
- `thru render [--target ...] [--style ...] [--minimal] [--delta]`
- `thru snapshot [--save]`
- `thru diff [--last N|--against <path>] [--json] [--schema-version <ver>]`

## Quality reporting

- `thru bench-flow`
- `thru qa-report [--json]`

## Exit codes

- `0`: success
- `1`: runtime/usage error
- `2`: schema mismatch for gated JSON commands
