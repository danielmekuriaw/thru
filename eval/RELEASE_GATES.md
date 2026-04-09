# thru Release Gates

Before release, all gates below must pass.

---

## Automated gates

| Gate | Threshold | How to verify |
|------|-----------|---------------|
| JSON schema validity | 100% | `thru handoff --delta --json` etc. parses |
| Duplicate detection | No double-count | Ingest same response twice, no duplicate reasoning |
| Lock/write | No corruption | Repeated init/ingest/export in sequence |
| Fixture replay | All pass | `thru eval-fixture eval/fixtures/<scenario>` |

---

## Extraction gates

| Gate | Threshold | How to verify |
|------|-----------|---------------|
| Promotion accuracy | ≥ 90% | Promoted items match expected ground truth |
| Major finding recall | ≥ 75% | Key decisions/risks captured |

---

## Delta handoff gates

| Gate | Threshold | How to verify |
|------|-----------|---------------|
| Paste-as-is acceptable | ≥ 80% | Human scores "would paste as-is" Yes |
| Token reduction | ≥ 50% | Delta shorter than full handoff |

---

## Reasoning gates

| Gate | Threshold | How to verify |
|------|-----------|---------------|
| Edge correctness | ≥ 85% | Edges match ground truth |
| Would use again | ≥ 7/10 | Human scores Yes |

---

## Workflow gates

| Gate | Threshold | How to verify |
|------|-----------|---------------|
| Strong E2E scenarios | ≥ 3 | thru clearly better than manual |

---

## Pass/fail summary

Run `thru eval-fixture` on all fixtures and human review. Report:

- Pass: all gates met
- Fail: list failed gates and scenarios
