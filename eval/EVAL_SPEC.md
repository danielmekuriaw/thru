# thru Release Evaluation Specification

This document defines how to verify that thru produces outputs that are **correct, useful, and better than the manual alternative** before release.

---

## 1. Evaluation Surfaces

Evaluate these five surfaces separately:

| Surface | Question |
|---------|----------|
| **A. `thru paste`** | Does it extract the right reasoning artifacts? |
| **B. `thru updates`** | Does it accurately reflect what changed? |
| **C. `thru handoff --delta`** | Is it good enough to paste into the next tool? |
| **D. `thru reasoning`** | Does it reflect the true solution logic? |
| **E. JSON contracts** | Do structured outputs match human outputs and stay stable? |

---

## 2. Fixture Structure

Each scenario in `eval/fixtures/<scenario>/`:

```
input/
  response_01.txt
  response_02.txt
  response_03.txt

expected/
  expected_candidates.json
  expected_promotions.json
  expected_updates.txt
  expected_handoff_delta.txt
  expected_reasoning.json

notes.md
```

**notes.md** — Human-written ground truth:

- decisions
- risks
- next steps
- open questions
- goal

---

## 3. Evaluation Levels

### Level 1 — Deterministic correctness (automated)

Compare actual vs expected for:

- extracted candidate kinds
- promoted state items
- reasoning graph edges
- delta outputs
- JSON schema validity

### Level 2 — Human usefulness (manual)

For each scenario, score 1–5:

- **paste**: Did this capture important findings? Miss anything? Noise? Would it save time?
- **handoff --delta**: Would I paste as-is? Need manual rewrite? Right changed context?
- **reasoning**: Did it help understand faster? Sensible links? Solution logic vs categorized notes?

### Level 3 — Baseline comparison

Compare thru against:

| Baseline | Description |
|----------|-------------|
| A. Manual quick summary | Human writes a short summary prompt |
| B. Markdown notes | Human keeps `task.md` |
| C. Raw chat snippet | Just paste the latest relevant chunk |

Metrics: speed, completeness, token length, ease of reuse, correctness.

---

## 4. Quality Metrics

### A. Extraction quality (`paste`)

| Metric | Target |
|--------|--------|
| precision | ≥ 0.85 |
| recall on major findings | ≥ 0.75 |
| promotion accuracy | ≥ 0.90 |
| noise rate | ≤ 0.20 |

### B. Delta quality (`updates`, `handoff --delta`)

| Metric | Target |
|--------|--------|
| paste-as-is acceptable | ≥ 80% of scenarios |
| token reduction vs full handoff | ≥ 50% |
| stale/irrelevant items | ≤ 20% of scenarios |

### C. Reasoning quality (`reasoning`)

| Metric | Target |
|--------|--------|
| edge correctness | ≥ 85% |
| helped understand faster than notes | ≥ 8/10 scenarios |
| would use again | ≥ 7/10 scenarios |

### D. Workflow value

| Metric | Target |
|--------|--------|
| time to handoff from pasted response | < 10 seconds |
| manual edits needed before paste | ≤ 20% of cases |
| evaluator prefers thru over baseline | ≥ 70% of cases |

---

## 5. Scenario Categories

| Category | Focus |
|----------|-------|
| 1. Architecture/design | decisions, tradeoffs, risks |
| 2. Debugging | discovered causes, rejected hypotheses, next steps |
| 3. Refactor/implementation | changed files, constraints, actions |
| 4. Research/analysis | claims, open questions, next investigations |
| 5. Noisy/low-signal | filtering junk, not over-promoting weak content |

---

## 6. Adversarial Tests

| Scenario | Check |
|----------|-------|
| Ambiguous response | Does thru over-promote? |
| Verbose fluff-heavy | Does it filter aggressively enough? |
| Contradictory responses | Does reinforcement/promotion behave sensibly? |
| Repeated imports | Duplicate detection and no double-counting |
| Repo anchor overload | Anchor selection bounded and relevant |

---

## 7. Release Gates

### Must pass

| Gate | Threshold |
|------|-----------|
| Promotion accuracy | ≥ 90% |
| Paste-as-is acceptable | ≥ 80% of scenarios |
| Reasoning edge correctness | ≥ 85% |
| Strong end-to-end scenarios | ≥ 3 where thru clearly beats manual |
| JSON contracts | All validate |
| Duplicate detection | No corruption |
| Lock/write | No corruption under repeated runs |

---

## 8. Key Questions

Every evaluation should answer:

1. **Did thru understand what mattered?**
2. **Did thru preserve it correctly?**
3. **Did thru show what changed clearly?**
4. **Did thru help the next tool continue with less work?**
5. **Was it better than what a user would do manually?**

---

## 9. Usage

```bash
# Run automated fixture replay (from repo root)
thru eval-fixture eval/fixtures/oauth-flow
thru eval-fixture eval/fixtures/debugging-session
thru eval-fixture eval/fixtures/refactor-session
thru eval-fixture eval/fixtures/research-session
thru eval-fixture eval/fixtures/noisy-session

# Human evaluation: use eval/RUBRIC.md
# Release gates: see eval/RELEASE_GATES.md
```

## 10. Fixture format

Each fixture may include:

- `goal.txt` — Goal to add before ingesting (one line)
- `input/response_01.txt`, `response_02.txt`, ... — Model responses to ingest
- `expected/expected_handoff_delta.txt` — Key phrases (one per line, use `OR` for alternatives)
- `expected/expected_updates.txt` — Key phrases that should appear in updates
- `expected/expected_reasoning.json` — `objective_contains`, `decisions_contain` (any match), or `skip: true`
