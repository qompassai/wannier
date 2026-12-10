# Comparison record — plain tool call vs Server Card

Filled from the payload's `tests/comparison.rs` run in the gate
battery (primo, 2026-12-09). The harness executes the same
workload — describing member `demo 1.0.0` for discovery — through both shapes.

| Axis | Plain tool-call shape | Extension shape (Server Card) |
|---|---|---|
| Correctness | live identity, always current | same identity fields, frozen at generation time |
| Latency / round-trips | 1 round-trip per session | 1 static fetch, pre-connection, reusable by crawlers at no server cost |
| Client-visible behaviour | only connected clients learn anything | catalogues and clients can discover the member before connecting |
| Failure modes | server down = no discovery at all | staleness: a card can outlive the endpoint it names; live values win on disagreement |

**Verdict (additive by default):** Additive: cards are generated alongside the registry entry for remote members; `server/discover` is never replaced or shadowed.
