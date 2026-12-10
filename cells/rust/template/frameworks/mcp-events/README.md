# MCP Events (`io.modelcontextprotocol/events`) — framework entry

- **Verdict:** ADOPT, POLL MODE ONLY (Owner ruling 2026-12-09 20:38 PT, overruling the audit's defer: Events implemented on gunsmith for census/drift events; push and webhook out of scope).
- **What it is:** a Beta extension (SEP-3415) exposing named, subscribable event types from upstream systems with three delivery modes — of which this estate adopts only stateless poll (`events/poll` with cursors); push and webhook are excluded (webhook is an SSRF-shaped surface).
- **Use-case fit:** MCP clients consuming estate signals (serve verdicts, drift reports, serving state). Estate-internal consumers stay on the file/hook fabric.
- **Wannier cell:** `cells/rust/templates/rmcp/events-poll-server`
- **Maintenance evidence:** extensions overview + audit §7, §10.1 item 6, checked 2026-12-09.
- **Links:** see the cell's `docs/LINKS.md` (official sources,
  dated).
