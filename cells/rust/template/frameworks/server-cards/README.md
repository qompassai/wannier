# MCP Server Cards (SEP-2127) — framework entry

- **Verdict:** ADOPT as a derived artefact (Owner ruling 2026-12-09 20:29 PT: card + AI Catalog generation folds into registry tranche T1).
- **What it is:** a static, self-contained JSON document describing a remote MCP server for pre-connection discovery — identity and remote endpoints only; primitives and capabilities are excluded by design, and `server/discover` remains the live source.
- **Use-case fit:** registry-listed members with a real remote endpoint; generated from the same census as server.json. Stdio-only members get identity-only cards or none — never an invented endpoint.
- **Wannier cell:** `cells/rust/templates/rmcp/server-card`
- **Maintenance evidence:** ext-server-card @ 28db12c (Apache-2.0; README still Experimental-bannered, overview Beta is stage of record), audit §6 + §10.1 item 3, checked 2026-12-09.
- **Links:** see the cell's `docs/LINKS.md` (official sources,
  dated).
