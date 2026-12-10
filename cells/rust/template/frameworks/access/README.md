# Enterprise-Managed Authorization + access pattern — framework entry

- **Verdict:** DEFER the EMA wire adoption (Owner ruling 2026-12-09 20:40 PT); ADOPT the managed-config pattern as this lab template.
- **What it is:** EMA makes an enterprise IdP the authoritative access decision-maker for MCP (SSO → ID-JAG via RFC 8693 → JWT-bearer exchange at the MCP AS). The access repo is its operational cousin: all access described as TypeScript data, PR-reviewed, applied by deploy (Pulumi) — hand edits are reverted as drift.
- **Use-case fit:** the Owner's coming multi-site remote management (5 remote sites) is the named setting where an IdP-centric model becomes testable; until then the pattern is exercised as a lab template.
- **Wannier cell:** `cells/rust/templates/access/managed-config`
- **Maintenance evidence:** access @ 82051a5 (no LICENSE — pattern only), ext-auth @ 7b5b697 (MIT), audit §2 + §10.1 item 9, checked 2026-12-09.
- **Links:** see the cell's `docs/LINKS.md` (official sources,
  dated).
