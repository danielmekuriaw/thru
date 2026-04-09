# Workspace Schema

This document defines the persisted artifact schema families in `.thru/`.

## Workspace structure

```text
.thru/
  config.toml
  profiles/
    <profile>.toml
  tasks/
    <task>/
      meta.json
      state.json
      config.toml
      ops.log
      candidates.jsonl
      responses/
        *.json
      snapshots/
        *.json
```

## `state.json` (canonical state)

Core fields:

- `schema_version` (number)
- `task` (string)
- built-ins: `goals`, `constraints`, `decisions`, `open_questions`, `next_steps`, `risks`
- `custom_items` (map<string, array>)
- `repo_anchors` (array<string>)

Each state item contains:

- `id`
- `text`
- `sources` (array<string>)
- `repo_anchors` (array<string>)
- `promoted_at`

## `candidates.jsonl`

Each line is a candidate object:

- `id`
- `kind`
- `text`
- `confidence`
- `source_response_id`
- `source_span` (optional)
- `repo_anchors`
- `status` (`new|reinforced|promoted|rejected|expired`)
- `created_at`

## `responses/*.json`

Response record fields:

- `id`
- `timestamp`
- `source`
- `response_text`
- `response_hash` (optional sha256 hash of response text)
- `repo_anchors`
- optional: `model`, `user_query`, `token_usage`

## `ops.log`

Append-only JSONL operation records:

- `id`
- `timestamp`
- `kind`
- optional `data` payload

## `meta.json`

- `name`
- `status`
- `active_profile`
- `created_at`
- `updated_at`

## `config.toml` scopes

Config may exist at:

- global (`~/.config/thru/config.toml`)
- workspace (`.thru/config.toml`)
- task (`.thru/tasks/<task>/config.toml`)
- profile (`.thru/profiles/<profile>.toml`)
