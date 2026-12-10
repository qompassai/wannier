# Comparison record — plain tool call vs OAuth CC (JWT assertion)

Filled from the payload's `tests/comparison.rs` run in the gate
battery (primo, 2026-12-09). The harness executes the same
workload — calling `estate_ping` on a remote HTTP MCP surface — through both shapes.

| Axis | Plain tool-call shape | Extension shape (OAuth CC (JWT assertion)) |
|---|---|---|
| Correctness | tool result under local transport trust | identical tool result, after assertion → token → per-request validation |
| Latency / round-trips | 0 extra round-trips | +1 token round-trip per token lifetime (cached until 30 s before expiry) |
| Client-visible behaviour | no client identity, no scope — the boundary is the transport | per-client identity + scope at the edge; the extension advertised in `server/discover` |
| Failure modes | anyone who reaches the process can call | typed refusals: 401 invalid_client/invalid token, 400 invalid_grant, 403 insufficient scope; replayed assertions refused |

**Verdict (additive by default):** Additive at the HTTP edge only: stdio members keep the plain shape unchanged; the comparison favours OAuth exactly where a remote endpoint exists.
