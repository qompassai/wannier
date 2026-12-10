# Comparison record — plain tool call vs Skills over MCP

Filled from the payload's `tests/comparison.rs` run in the gate
battery (primo, 2026-12-09). The harness executes the same
workload — delivering skill `demo`'s SKILL.md to a client — through both shapes.

| Axis | Plain tool-call shape | Extension shape (Skills over MCP) |
|---|---|---|
| Correctness | bytes as read from disk | identical bytes, proven against the manifest digest |
| Latency / round-trips | 1 local read, zero round-trips | list + read round-trips; manifest retained for verification |
| Client-visible behaviour | client trusts the filesystem path it read | client verifies size + SHA-256 per file; approvals bind to the exact URI+digest set and revoke on change |
| Failure modes | a swapped or truncated file is invisible | any digest/size mismatch refuses the whole skill, by name |

**Verdict (additive by default):** Additive: the census (findability) and filesystem loading stay; MCP delivery is added where a remote fleet client needs verified delivery.
