# Why Hardin's width-three recurrence starts at height eight. Extending the enumeration of Dougherty-Bliss et al. for Hardin's width-two recurrence and Mathar's series

**Authors:** Haobo Ma, Wenlin Zhang

Hardin’s empirical recurrence from n = 4 and Mathar’s series (OEIS A206981, revision 17, first formula) follow from the two-column enumeration of Dougherty-Bliss et al. (2024–25, companion example A206981). The column count of Munarini and Zagaglia Salvi (pp. 3–5) gives 4F(n+1)² binary n × 2 arrays avoiding 010 and 101. We extend the enumeration by determining the recurrence order with separate change weights. Unequal positive change weights raise the least order from three to four. At width three, eight row pairs have no continuation. They account for the sole exception to the order-five relation among n ≥ 6, a discrepancy of 16 at n = 7. At widths three through seven we prove sharp orders 5, 11, 25, 50, 86 and sharp starting heights 8, 14, 28, 54, 93. The recurrences persist with the first two rows fixed.

- PDF: [frozen public file](paper.pdf)
- DOI: [https://doi.org/10.5281/zenodo.25447374](https://doi.org/10.5281/zenodo.25447374)
- Concept DOI: [https://doi.org/10.5281/zenodo.25447373](https://doi.org/10.5281/zenodo.25447373)
- License: CC-BY-4.0
- Version: 5
- Mathesis record: [hardin-a206981-width-two-recurrence](https://mathesis-omega-research.apps.chrono-ai.fun/papers/hardin-a206981-width-two-recurrence?version=5)

## How to cite

Haobo Ma, Wenlin Zhang (2026). Why Hardin's width-three recurrence starts at height eight. Extending the enumeration of Dougherty-Bliss et al. for Hardin's width-two recurrence and Mathar's series. Mathesis, version 5. https://doi.org/10.5281/zenodo.25447374

## Statement progress

| Statement | Formalization status | Source | Verification basis |
|---|---|---|---|
| Theorem (s1) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/e277c80d045570daf43bd03b4e313f7ce457b4e2/D5/S1/Words/AdmissibleWords/HardinWidthTwoRecurrence.lean) | No public receipt |
| Corollary (s2) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/e277c80d045570daf43bd03b4e313f7ce457b4e2/D5/S1/Words/AdmissibleWords/HardinWidthTwoRecurrence.lean) | No public receipt |
| Theorem (s3) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/e277c80d045570daf43bd03b4e313f7ce457b4e2/D5/S1/Words/AdmissibleWords/HardinWidthTwoRecurrence.lean) | No public receipt |
| Theorem (s4) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/e277c80d045570daf43bd03b4e313f7ce457b4e2/D5/S1/Words/AdmissibleWords/HardinWidthTwoRecurrence.lean) | No public receipt |
| Theorem (s5) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/e277c80d045570daf43bd03b4e313f7ce457b4e2/D5/S1/Words/AdmissibleWords/HardinWidthTwoRecurrence.lean) | No public receipt |
| Corollary (s6) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/e277c80d045570daf43bd03b4e313f7ce457b4e2/D5/S1/Words/AdmissibleWords/HardinWidthTwoRecurrence.lean) | No public receipt |

## Prove a result from this paper

For a ready paper-owned target, read its statement, mathematical value and source in `lean/targets.json`, then the exact proposition in `lean/targets/TARGET_ID/Target.lean`. In GitHub's browser editor, edit `lean/proofs/TARGET_ID/Solution.lean` and optional helpers under `lean/proofs/TARGET_ID/Modules/`, then open one target per pull request. Read the **Mathesis paper proof** check on that revision. This route needs no local Rust or Lean build, NyxID API token or shared-request registration. See [CONTRIBUTING.md](CONTRIBUTING.md) for the proof declaration, optional local setup and other contribution routes.

Mathesis aggregates paper targets and existing shared requests in one task pool and leaderboard, preserving original proof evidence and existing credit eligibility. Original paper authors and proof contributors remain separate; `formalization/nodes.json` retains the projected statement evidence and attribution. If this repository has no ready paper-owned target, follow the target's linked action in the Mathesis task pool.
