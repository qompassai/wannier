# Skills over MCP (`io.modelcontextprotocol/skills`) — framework entry

- **Verdict:** ADOPT as a template (Owner ruling 2026-12-09 20:37 PT: Skills over MCP implemented inside registry tranche T2, gunsmith-side only).
- **What it is:** a Beta extension (SEP-2640) serving Agent Skills as MCP resources: `skills/list` with unchanged frontmatter + a full SHA-256 file manifest, `skills/get`, bytes via `resources/read`, host-side digest verification with approvals bound to the URI+digest set.
- **Use-case fit:** in-fleet skill delivery from the skill authority (gunsmith) to fleet clients; the census remains the findability layer. Not a public surface; not bespoke-side without its own Bloch-scoped ruling.
- **Wannier cell:** `cells/rust/templates/rmcp/skills-server`
- **Maintenance evidence:** ext-skills @ c040fe2 (Apache-2.0), audit §5 + §10.1 item 4, checked 2026-12-09.
- **Links:** see the cell's `docs/LINKS.md` (official sources,
  dated).
