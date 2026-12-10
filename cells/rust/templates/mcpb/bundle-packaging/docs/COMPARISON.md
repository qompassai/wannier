# Comparison record — plain tool call vs MCPB bundle

Filled from the payload's `tests/comparison.rs` run in the gate
battery (primo, 2026-12-09). The harness executes the same
workload — distributing the same local server to a desktop host — through both shapes.

| Axis | Plain tool-call shape | Extension shape (MCPB bundle) |
|---|---|---|
| Correctness | server runs after manual config | identical server bytes, installed from a validated manifest |
| Latency / round-trips | user hand-writes client config (command, args, env) | one install act; host prompts declared user_config |
| Client-visible behaviour | install correctness depends on the user's reading of a README | manifest is machine-checked before install; digest record verifies the bundle |
| Failure modes | wrong paths/env fail at first run, unrecorded | invalid manifests refuse at validation; embedded secrets refuse by name |

**Verdict (additive by default):** Additive by construction: the add-on wraps a server template without changing it; adopt where a desktop-host audience exists.
