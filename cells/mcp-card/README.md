# mcp-card — the unified MCP card standard cell

Estate-authored SFW template (Owner commission, 2026-12-24).
Bloch label: **sfw** (wannier is the SFW template home).

The one card page for an MCP server on qompass.ai, modelled on
the Mcprush server card and adapted to the estate's registries:
header badges (only the facts the registry honestly carries),
*What it does*, *Quickstart*, and exactly six tabs — Overview ·
Tools · Versions · Security · Playground · Skills. No price
tab, no pricing content. The Playground tab is a labelled,
non-functional placeholder. The Skills tab lists the skills
aligned to the server under skills over MCP (SEP-2640) from
generated registry data. The Security tab posts the voluntary-
standards shelf check-by-check (RATINGS.md 2026-12-09, §4:
SLSA provenance, OpenSSF Scorecard per-check, OSV in CVSS
bands, CycloneDX contents, OpenSSF Best Practices criteria,
NIST SSDF producer practices; NIST AI RMF / ISO 42001 named as
not adapted per-entry) plus the security score the 2026-12-24
ruling adds — a deterministic formula over the same check rows,
defined in the SPEC. The card also carries the server's Zenodo
DOI element (concept DOI preferred for citation, displayed
only when verified resolving) and the DOI furniture shape
(.zenodo.json + CITATION.cff) synced with the About page's
identity source of record (the site's content/cv.toml).

The payload lives under `template/`: `SPEC.md` is the standard
itself; `mcp-card.rs.jinja` is the component skeleton;
`mcp-card.css` the styles; `check_mcp_card.py` the mechanical
conformance checker every built page must pass.
