# Links — rmcp

Official sources first. Currency evidence checked against primary
sources on **2026-12-09** — this is the re-check the follow-on
census (row 1) required: the 2026-11-29 frameworks-research verdict
for rmcp was UNVERIFIED (a rate-limited pass, no adverse evidence),
so the release and activity checks were re-run firsthand before
pinning.

## Official

- Documentation: https://docs.rs/rmcp
- Repository: https://github.com/modelcontextprotocol/rust-sdk
- Changelog / releases: https://github.com/modelcontextprotocol/rust-sdk/releases
- crates.io: https://crates.io/crates/rmcp
- MCP specification: https://modelcontextprotocol.io/specification/2026-07-28
- MCP registry: https://registry.modelcontextprotocol.io/
- Community / support: https://github.com/modelcontextprotocol/rust-sdk/discussions

## Currency evidence (re-check, 2026-12-09)

- Latest release: **rmcp 3.13.0** — crates.io reports
  `max_stable_version` 3.13.0, updated 2026-12-09T14:53:55Z, and
  GitHub release `rmcp-v3.13.0` was published 2026-12-09T14:54:08Z;
  the two primary sources agree. Passes the 12-month
  release-recency check. **This cell pins `=3.13.0`.**
- Default-branch activity: commit `ccceebcac592` on 2026-12-09
  (18:53Z), repository `pushed_at` 2026-12-09T18:59:50Z — GitHub
  API, queried 2026-12-09. Passes the 6-month activity check.
- Death flags: none — repository is not archived, no deprecation
  or EOL notice in the repo or docs (checked 2026-12-09).
- Governance: the official Model Context Protocol project
  (Anthropic-originated, Agentic AI Foundation), maintained in the
  open at the repository above.
- Verdict after re-check: **CURRENT** (supersedes the 2026-11-29
  UNVERIFIED research verdict for pinning purposes; the research
  set itself is not rewritten here).

## Estate exemplars (codification sources)

- theodolite — `~/.GH/Qompass/theodolite` / /opt/theodolite:
  headless LSP bridge; its Cargo.toml carries the estate feature
  discipline (`default-features = false`, `features = ["server"]`)
  and the fleet-era note (D-113).
- fathom — `~/.GH/Qompass/fathom` / /opt/fathom: RE server with the
  same `server.json` registry shape this cell's payload follows.
- The fleet's servers carry `server.json` (schema
  `https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json`)
  and `.well-known/agent-card.json`; the payload templates both.
