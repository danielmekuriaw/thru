# thru Human Evaluation Rubric

Score each surface 1–5 (1 = poor, 5 = excellent). Also answer the binary question for each.

---

## 1. `thru paste` output

| Criterion | 1 | 2 | 3 | 4 | 5 |
|-----------|---|---|---|---|---|
| **Correctness** | Many wrong extractions | Some errors | Mostly correct | Minor errors |
| **Completeness** | Missed important findings | Missed some | Captured most | Captured all important |
| **Noise control** | Mostly junk | Too much noise | Moderate noise | Low noise |
| **Usefulness** | Not useful | Barely useful | Somewhat useful | Very useful |

**Binary: Would this save you time vs manual note-taking?** Yes / No

---

## 2. `thru handoff --delta` output

| Criterion | 1 | 2 | 3 | 4 | 5 |
|-----------|---|---|---|---|---|
| **Clarity** | Confusing | Hard to follow | Acceptable | Clear |
| **Conciseness** | Too verbose | Somewhat verbose | Appropriate | Concise |
| **Portability** | Not pasteable | Needs heavy edit | Minor edits | Paste as-is |
| **Sufficiency** | Missing key context | Missing some | Mostly sufficient | Sufficient for next tool |

**Binary: Would you paste this into the next tool as-is?** Yes / No

---

## 3. `thru reasoning` output

| Criterion | 1 | 2 | 3 | 4 | 5 |
|-----------|---|---|---|---|---|
| **Logical structure** | No structure | Weak structure | Some structure | Clear structure |
| **Trustworthiness** | Links wrong | Some wrong links | Mostly correct | Links correct |
| **Usefulness** | Not helpful | Barely helpful | Somewhat helpful | Very helpful |
| **Distinctiveness** | Just category dump | Slightly better | Clearly better | Feels like solution logic |

**Binary: Would you use this again?** Yes / No

---

## 4. Overall

**Binary: Would you actually use thru in a real workflow?** Yes / No

---

## 5. Baseline comparison

For each scenario, compare thru output vs:

- **Manual summary**: A human writes a short summary prompt (2–3 min)
- **Markdown notes**: A human keeps `task.md` (ongoing)
- **Raw chat paste**: Just paste the latest relevant chunk

**Which would you prefer for this scenario?** thru / Manual / Markdown / Raw

---

## 6. Scoring notes

- **Prefer strict scoring.** 3 = acceptable, 4 = good, 5 = excellent.
- **The binary questions matter more than sub-scores.**
- **If you would not paste as-is, note what you would change.**
