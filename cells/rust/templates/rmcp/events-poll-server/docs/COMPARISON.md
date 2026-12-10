# Comparison record — plain tool call vs Events (poll)

Filled from the payload's `tests/comparison.rs` run in the gate
battery (primo, 2026-12-09). The harness executes the same
workload — a consumer following `verdict.landed` occurrences — through both shapes.

| Axis | Plain tool-call shape | Extension shape (Events (poll)) |
|---|---|---|
| Correctness | latest state correct; history between reads is lost | same terminal state plus the full delta since the cursor |
| Latency / round-trips | 1 read per check, transferring full state every time | 1 poll per check, transferring only events after the cursor |
| Client-visible behaviour | consumer diffs snapshots itself; gaps are silent | cursor + eventId dedup; `truncated: true` names unrecoverable gaps |
| Failure modes | missed occurrences between polls are invisible | missed occurrences are delivered on the next poll (at-least-once) or the gap is explicitly truncated |

**Verdict (additive by default):** Additive: poll mode is adopted for MCP consumers; estate-internal file/hook consumers keep the plain shape. Push/webhook remain excluded regardless of comparison.
