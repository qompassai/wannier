# Links — official sources, dated evidence

Checked 2026-12-09 against the primary sources.

## MCP Apps (the extension this cell implements)

- **Repository of record:** https://github.com/modelcontextprotocol/ext-apps
  (read firsthand 2026-12-09: README, `specification/2026-01-26/apps.mdx`,
  examples). Licence: the repo carries an Apache-2.0 LICENSE
  (its README badge reads Apache 2.0; GitHub's detector reports
  NOASSERTION, so this cell re-derives the pattern in estate
  code — the gunsmith pilot's shape — and copies no repo text
  or code).
- Specification: `specification/2026-01-26/apps.mdx` in that
  repo (Stable) and https://modelcontextprotocol.io/extensions/apps/overview.
- SEP-1865 (MCP Apps): Final 2026-01-26 — the first official MCP
  extension. Settings object: `{mimeTypes: [...]}` (REQUIRED);
  tool link: `_meta.ui.resourceUri` plus optional `visibility`
  (default `["model", "app"]`); resource `_meta.ui` carries
  `csp` and `permissions`; the View lifecycle is
  `ui/initialize` → `ui/notifications/initialized`, data arrives
  via `ui/notifications/tool-input` / `tool-result`, and
  `structuredContent` is the UI-optimised form of a tool result
  (not added to model context). Deltas from these points are
  folded into the payload; see the cell README's pattern list.
- Extensions framework + lifecycle (SEP-3392):
  https://modelcontextprotocol.io/extensions/overview
- Estate audit of record: `~/workspace/mcp-extensions-audit-20261209/AUDIT.md`
  §3 (Apps) and its §10 addendum (the gunsmith pilot, gunsmith
  0.4.0, commit `250f4a0` on `pax/gunsmith-apps-pilot-20261209`).

## rmcp (the SDK)

- Repository: https://github.com/modelcontextprotocol/rust-sdk
- Crate: https://crates.io/crates/rmcp — this cell pins `=3.8.0`,
  the fleet pin of record (D-113) and the version the gunsmith
  pilot proved the Apps pattern against (its `Cargo.lock`,
  checked 2026-12-09). Note: the sibling `mcp-server` cell pins
  a newer rmcp for the plain-server shape; an rmcp version move
  is a fleet event, and this cell follows the pilot, not the
  sibling, until the fleet moves as one.
- Protocol era: 2026-07-28 (fleet standard D-113, modern-era
  only) — https://modelcontextprotocol.io/specification/2026-07-28

## The neighbour repositories (read 2026-12-09; notes in docs/EXTENSIONS.md)

- Conformance: https://github.com/modelcontextprotocol/conformance
  — server scenarios (`server-initialize`, `tools-list`,
  `tools-call-*`, `resources-*`), `--requirements <revision>`
  requirement sets, expected-failures baselines. Licence
  NOASSERTION (unclear) — scenarios folded by name, re-derived.
- MCP Bundles: https://github.com/modelcontextprotocol/mcpb
  — `MANIFEST.md` (manifest_version 0.3, updated 2025-12-02),
  `CLI.md`. Licence: Apache-2.0 for new contributions, existing
  code MIT (repo's own statement).
- Reference servers: https://github.com/modelcontextprotocol/servers
  — Everything / Fetch / Filesystem / Git / Memory /
  Sequential Thinking / Time. Licence as mcpb's.
- Tasks: https://github.com/modelcontextprotocol/ext-tasks
  (Apache-2.0). Server Cards:
  https://github.com/modelcontextprotocol/ext-server-card
  (Apache-2.0; its README still carries the Experimental
  banner — SEP-2127's stage per the extensions overview is
  Beta; the discrepancy is the audit's, recorded there).
  Skills: https://github.com/modelcontextprotocol/ext-skills
  (Apache-2.0, Beta). Auth: https://github.com/modelcontextprotocol/ext-auth
  (MIT). Experimental: experimental-ext-tool-annotations
  (NOASSERTION), experimental-ext-interceptors (Apache-2.0),
  experimental-ext-variants (Apache-2.0).

## Host support (rendering side, for context)

Per the audit (§3, read 2026-12-09): Claude / Claude Desktop,
VS Code Copilot, Microsoft 365 Copilot, Goose, Postman, MCPJam,
Archestra render MCP Apps today; the ext-apps README (read the
same day) additionally lists ChatGPT, mcp-use, and the Alpic
Playground. No estate client renders Apps yet; this template's
value is the conformance-proven server shape plus the
structural text fallback.
