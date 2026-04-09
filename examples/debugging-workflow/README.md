# Debugging Workflow Example

Goal: keep hypotheses, risks, and experiments coherent across tools.

## Flow

```bash
thru init auth-regression --profile planning
thru add goal "Fix intermittent token refresh failure"
thru add question "Is failure caused by race condition or stale cache?"

thru handoff --style planning
# paste to model/tool and investigate

thru capture gpt
thru timeline --last 10
thru stats
thru diff --json --schema-version 1.0
```

## Expected outcome

- stable investigation memory across sessions
- explicit timeline of reasoning events
- machine-readable diffs for CI/review workflows
