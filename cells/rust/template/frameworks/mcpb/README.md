# MCPB (MCP Bundles) — framework entry

- **Verdict:** ADOPT as a cross-cutting packaging add-on (family expansion, Owner 2026-12-09 21:05 PT).
- **What it is:** `.mcpb` bundles: zip archives containing a local MCP server plus a root `manifest.json` (manifest_version 0.3) describing identity, server type/entry point, and user-config prompts — enabling one-click installation in supporting desktop hosts.
- **Use-case fit:** any local server template in the family whose audience installs into a desktop host. Not for remote servers (those use Server Cards / the registry).
- **Wannier cell:** `cells/rust/templates/mcpb/bundle-packaging`
- **Maintenance evidence:** mcpb @ 70fe3b3 (mixed licence, facts only), checked 2026-12-09.
- **Links:** see the cell's `docs/LINKS.md` (official sources,
  dated).
