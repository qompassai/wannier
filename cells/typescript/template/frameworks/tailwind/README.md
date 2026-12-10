# Tailwind CSS — TypeScript/CSS

- **Verdict:** CURRENT (2026-12-09) — framework entry only. This
  entry catalogues Tailwind CSS for a future site cell; **no
  template ships in it yet.** No estate consumer exists at
  creation: the entry was created ahead of a named consumer by
  Owner ruling (Matt, 2026-12-09 18:11 PT), overruling the
  bank-until-consumer recommendation in the external-skills
  evaluation (`ext-skills-tailwind-cell`,
  `~/workspace/external-skills-eval-20261209/EVALUATION.md` §1.5,
  item A7). A tailwind cell is a separate act, behind a named
  consumer and its own ruling.
- **What it is:** A utility-first CSS framework. In v4 the
  framework is configured CSS-first: the stylesheet itself is the
  config — `@theme` declares design tokens as CSS variables,
  `@custom-variant` declares variants, `@utility` declares custom
  utilities — and the compiler generates exactly the utilities the
  scanned sources use. The v3 JavaScript config file
  (`tailwind.config.ts`) is no longer the centre; it survives only
  as a legacy compatibility route.
- **Use-case fit:** The right tool when an estate web surface
  wants design-token-driven utility styling with the token system
  living in CSS beside the markup that consumes it — static sites
  and app shells in the TypeScript/CSS class. Not the right tool
  for the estate's native surfaces (Slint carries its own styling
  model; the design-lock family already expresses estate tokens
  for those), and not a component library: Tailwind supplies
  utilities and tokens, not finished components.
- **Wannier cell:** none yet. Census row 43 (Tailwind CSS +
  Bootstrap × site, follow-on census) names the prospective cell
  — TypeScript/CSS × Tailwind × site, Tier 3, priced 1.5–2.5,
  build-on-need. When a consumer names itself, the cell is built
  to CELL-SHAPE and seeded from this entry's docs pack
  (`RULES.md`, beside this file): its `@theme` payload shape and
  its rules carry over; the cell — not this entry — is what gets
  registered in `catalogue.yml` (CELL-SHAPE §6: catalogue entries
  are cells, and `check_catalogue` requires a `wannier.yml` at
  the registered ref, which an entry-only directory does not
  have).
- **Docs pack:** `RULES.md` in this directory — the Tailwind v4
  design-system rules in the adopted rule format
  (TEMPLATE-STANDARD §6: small, individually-referenced,
  severity-tagged entries), re-derived for the estate from the
  evaluated Tailwind Design System v4 material and the official
  v4 documentation. That source skill carried no stated licence;
  nothing is copied from it — the rules are restated from the
  v4 mechanisms themselves.
- **STACK-FIT:** no cell in STACK-FIT; census row 43 is the
  record of estate fit (no source names an estate project on
  Tailwind).

## Maintenance evidence (checked 2026-12-09)

- Latest release: v4.3.5 — the npm registry's `tailwindcss`
  latest dist-tag and the top entry of the GitHub releases page
  agree (both queried 2026-12-09). Passes the 12-month
  release-recency check.
- Default-branch activity: commits at HEAD of `main` on the day
  of checking (2026-12-09) —
  https://github.com/tailwindlabs/tailwindcss/commits/main/ —
  passes the 6-month activity check.
- Death flags: none found — repository not archived, no
  deprecated / EOL / unmaintained notice in the repo or docs
  (2026-12-09).
- Governance: Tailwind Labs (Adam Wathan, Robin Malfait,
  Jonathan Reinink and contributors) —
  https://github.com/tailwindlabs/tailwindcss/graphs/contributors

## Links

- Official documentation: https://tailwindcss.com/docs
- Reference / API (theme variables):
  https://tailwindcss.com/docs/theme
- Repository: https://github.com/tailwindlabs/tailwindcss
- Changelog / releases:
  https://github.com/tailwindlabs/tailwindcss/releases
- Community / support: https://tailwindcss.com/community
