# alpine — JavaScript x Alpine.js template-bridge template

A wannier cell that renders the estate's Alpine.js shape: a
server-rendered page (the Python stack owns the data and the first
render) enhanced in place by Alpine.js 3.17.6, vendored as a single
script with no build step.

- **Use when:** the page is rendered by a server template stack
  (Django/Jinja-style) and needs in-page behaviour only — dropdowns,
  toggles, client-side filtering of rows the server already rendered.
- **Use instead:** a buildable SPA framework cell (Vue/React/Svelte)
  when the client owns routing or data fetching; htmx when behaviour
  should be driven by server round-trips instead of local state. Alpine
  and htmx are routinely deployed together over the same templates.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).

## Pins

| Package | Version | Role |
| --- | --- | --- |
| alpinejs | 3.17.6 | runtime, vendored (`template/assets/alpine.min.js`) |
| vitest | 5.1.2 | test tooling only |
| jsdom | 31.3.0 | test tooling only |
| @biomejs/biome | 2.6.11 | lint/format tooling only |

`package.json` carries no runtime dependency: Alpine ships as the
vendored artefact (sha256 recorded in `docs/FRAMEWORK-CHOICE.md`).

## Gates

1. `wannier copy` renders with `--defaults` and with
   `account=ntranch, project_name=gate-probe`; `wannier verify`
   passes on both renders.
2. `pnpm install --frozen-lockfile` passes in both renders (the
   lockfile covers dev tooling only and survives re-render under a
   different project name).
3. `pnpm test` — Vitest + jsdom load the rendered `index.html` and the
   vendored Alpine, start Alpine, and assert real behaviour: the
   dropdown button toggles its panel, and typing in the filter input
   hides non-matching rows.
4. `pnpm lint` — `biome check .` over the cell's own sources (the
   vendored minified artefact is excluded, named in `biome.json`,
   as is wannier's generated `.wannier-answers.yml`).
5. No build step exists by design (recorded, not skipped silently).
6. scip-typescript indexes the render with no errors.
7. `python3 -m py_compile pairing/server.py` passes.

- **Licence:** payload code Apache-2.0; Alpine.js is MIT (npm
  registry record for alpinejs@3.17.6, verified 2026-12-15).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
Pairing contract: `docs/PAIRING.md`.
