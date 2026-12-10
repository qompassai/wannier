# Comparison record — plain tool call vs Managed config (EMA lab shape)

Filled from the payload's `tests/comparison.rs` run in the gate
battery (primo, 2026-12-09). The harness executes the same
workload — granting `relief` the `auditors` role for a site — through both shapes.

| Axis | Plain tool-call shape | Extension shape (Managed config (EMA lab shape)) |
|---|---|---|
| Correctness | the grant as typed — including its typos | the grant as validated; unknown roles/permissions refuse by name |
| Latency / round-trips | 0 steps: the hand edit is the apply | validate + plan precede apply; the plan is reviewable before anything changes |
| Client-visible behaviour | no record of intent; drift is invisible | one reviewed document is the intent of record; hand edits read as drift against it |
| Failure modes | duplicate grants, unknown roles, and downgrades land silently | each refuses at validation, before any apply |

**Verdict (additive by default):** The comparison favours managed-config wherever more than one site/person is administered; for a single operator it stays a lab pattern (the ruled DEFER). Additive: nothing existing is converted by this entry.
