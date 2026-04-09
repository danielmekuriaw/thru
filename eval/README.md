# thru Release Evaluation Pack

This directory contains the evaluation infrastructure for verifying thru outputs before release.

## Quick start

```bash
# From repo root
thru eval-fixture eval/fixtures/oauth-flow
thru eval-fixture eval/fixtures/debugging-session
thru eval-fixture eval/fixtures/refactor-session
thru eval-fixture eval/fixtures/research-session
thru eval-fixture eval/fixtures/noisy-session
```

## Contents

| File | Purpose |
|------|---------|
| [EVAL_SPEC.md](EVAL_SPEC.md) | Evaluation specification: surfaces, levels, metrics |
| [RUBRIC.md](RUBRIC.md) | Human scoring rubric (1–5 scale) |
| [RELEASE_GATES.md](RELEASE_GATES.md) | Pass/fail thresholds for release |
| [fixtures/](fixtures/) | Gold-standard scenarios |

## Fixtures

| Fixture | Type | Focus |
|---------|------|-------|
| oauth-flow | Architecture/design | decisions, tradeoffs, risks |
| debugging-session | Debugging | causes, hypotheses, next steps |
| refactor-session | Refactor/implementation | changed files, constraints |
| research-session | Research/analysis | claims, questions, investigations |
| noisy-session | Adversarial | filtering junk, no over-promotion |

## Evaluation workflow

1. **Automated** — Run `thru eval-fixture` on all fixtures
2. **Human** — Score paste, handoff --delta, reasoning using [RUBRIC.md](RUBRIC.md)
3. **Baseline** — Compare vs manual summary, markdown notes, raw chat
4. **Gates** — Check [RELEASE_GATES.md](RELEASE_GATES.md) before release
