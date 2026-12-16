# htmx — JS × htmx template-bridge cell

A wannier cell that renders a server-rendered web page in the htmx
shape: the Python server owns the HTML, and htmx — one vendored file,
no build step — swaps server-returned fragments into the page. The
example is an items browser: `index.html` (full page, htmx load
trigger + reload button), `partials/items.html` (the fragment), and
`pairing/server.py` (a Django sketch in the django-htmx pattern).

- **Use when:** the page is server-rendered by a Python template
  stack (Django templates, Jinja) and interactivity is fragment
  swaps — lists, forms, partial refreshes — with no client app.
- **Use instead:** a client-rendered app with local state (the Vue /
  React / Svelte cells); a build-step asset pipeline (this cell has
  none by design); anything that needs client-side routing.
- **Use-case:** `server-rendered-fragments`.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).

## Pins

| What | Pin | Licence |
| --- | --- | --- |
| htmx.org | 2.0.11 (vendored `dist/htmx.min.js`) | 0BSD |
| vitest (dev, gate tooling) | 5.1.2 | MIT |
| jsdom (dev, gate tooling) | 31.3.0 | MIT |
| @biomejs/biome (dev, gate tooling) | 2.6.11 | MIT |

Vendored artefact sha256:
`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`
(npm package `htmx.org@2.0.11`, file `dist/htmx.min.js`).

## Gates

- wannier copy ×2 (`--defaults`; `account=ntranch` +
  `project_name=gate-probe`) and wannier verify ×2 exit 0.
- `pnpm install --frozen-lockfile` exits 0 in both renders (the
  lockfile covers dev tooling only and survives re-render under a
  different project name).
- Build step: none — recorded as "no build step by design".
- `pnpm test` (Vitest + jsdom): wiring assertions plus the behaviour
  test — vendored htmx, stubbed XMLHttpRequest, click issues
  `GET /items/` and the fragment swaps into `#items`.
- `pnpm lint` (Biome over the authored JS/JSON; the vendored file is
  excluded by name).
- scip-typescript index over the render: index produced, no errors.
- `python3 -m py_compile pairing/server.py` passes.
- Employer-name grep over the cell = 0 hits.

- **Licence:** payload code Apache-2.0; htmx is 0BSD (Zero-Clause
  BSD).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`. Pairing contract:
`docs/PAIRING.md`.
