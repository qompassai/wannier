# Comparison record — plain tool call vs Tasks

Filled from the payload's `tests/comparison.rs` run in the gate
battery (primo, 2026-12-09). The harness executes the same
workload — `long_work("report")` — a model long-running tool run — through both shapes.

| Axis | Plain tool-call shape | Extension shape (Tasks) |
|---|---|---|
| Correctness | result bytes `done:report`, produced in the call | identical bytes, carried by the terminal task state |
| Latency / round-trips | 1 round-trip, blocking for the whole runtime | 3 round-trips (create + 2 polls in the model); client is free between them |
| Client-visible behaviour | client waits; a disconnect loses the run | durable handle; holds surface as `input_required`; result retrievable after disconnect |
| Failure modes | timeout = lost work, no handle to inspect | terminal `failed`/`cancelled` states carry the error; terminal tasks refuse further transitions |

**Verdict (additive by default):** Convert only long or approval-gated tools (the harness shows the round-trip cost is real). Short tools stay plain — the cell's own default.
