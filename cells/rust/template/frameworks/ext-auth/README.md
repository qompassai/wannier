# OAuth Client Credentials (`io.modelcontextprotocol/oauth-client-credentials`) — framework entry

- **Verdict:** ADOPT NOW, JWT-assertion only (Owner ruling 2026-12-09 20:38 PT, overruling the audit's defer; capability built the same evening in the oauth-cc adoption).
- **What it is:** the Stable ext-auth extension for machine-to-machine MCP access: the client authenticates to the AS with an RFC 7523 JWT assertion (`private_key_jwt` — the only form this estate implements; no client secrets), receives a short-lived bearer token, and the server validates it per request against the AS JWKS.
- **Use-case fit:** remote HTTP MCP endpoints — built ahead of the first one, per the build-ahead doctrine. Local stdio members keep transport trust.
- **Wannier cell:** `cells/rust/templates/rmcp/oauth-server`
- **Maintenance evidence:** ext-auth @ 7b5b697 (MIT), audit §1 + §10.1 item 7, estate build `~/workspace/oauth-cc-adoption-20261209/` (18/18 gates), checked 2026-12-09.
- **Links:** see the cell's `docs/LINKS.md` (official sources,
  dated).
