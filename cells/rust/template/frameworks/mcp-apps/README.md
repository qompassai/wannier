# MCP Apps (`io.modelcontextprotocol/ui`) — framework entry

- **Verdict:** ADOPT as a template (Owner ruling 2026-12-09
  20:37 PT commissioned the gunsmith pilot; 2026-12-09 20:57 PT
  commissioned this authoring-assets lane). Server-side
  conformance shape of record for the estate.
- **What it is:** the first official MCP extension (SEP-1865,
  Final 2026-01-26, Stable). A tool declares
  `_meta.ui.resourceUri` pointing at a predeclared `ui://`
  resource whose content is HTML (`text/html;profile=mcp-app`);
  a host renders it in a sandboxed iframe and the app talks back
  over a postMessage JSON-RPC dialect (`ui/initialize`,
  `tools/call`, …). Server-side conformance is deliberately
  thin: declare the extension, register UI templates as
  ordinary resources, link tools via `_meta`, and still return
  a meaningful text result for clients that did not declare the
  capability.
- **Use-case fit:** read-only dashboards over live server data
  whose text form is already complete — fleet censuses, drift
  rolls, approval queues, verdict packs. Not a replacement for
  the estate's Slint surfaces (dual-usability doctrine): an
  addition for hosts that render Apps, never the only path.
- **Wannier cell:** `cells/rust/templates/rmcp/mcp-app-server`
  (own use-case entry under the rmcp framework; placement
  reasoning in that cell's README). Pilot of record: gunsmith
  0.4.0 (`250f4a0`, `pax/gunsmith-apps-pilot-20261209`).
- **Maintenance evidence:** SEP-1865 Final 2026-01-26;
  extensions framework SEP-3392 (Experimental → Beta → Stable
  lifecycle); estate audit
  `~/workspace/mcp-extensions-audit-20261209/AUDIT.md` §3,
  checked 2026-12-09. Host support at audit time: Claude /
  Claude Desktop, VS Code Copilot, Microsoft 365 Copilot,
  Goose, Postman, MCPJam, Archestra; no estate client renders
  Apps yet.
- **Links:** see the cell's `docs/LINKS.md` (official sources,
  dated).
