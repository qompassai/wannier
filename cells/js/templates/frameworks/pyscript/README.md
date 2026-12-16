# pyscript — JS × PyScript template-bridge cell

A wannier cell that renders a web page whose frontend is Python:
PyScript boots a Python interpreter (Pyodide) in the browser and
`main.py` — ordinary Python, fetched from the same origin — does the
DOM work. The example is an items browser: `index.html` (loading the
vendored core), `main.py` (fetch `/api/items`, render the list, wire
the refresh button), `pyscript.toml` (the pinned interpreter), and
`pairing/server.py` (a Django sketch — the same Python on both sides
of the wire).

- **Use when:** the team writes Python and the page's interactivity
  is modest DOM work — fetch JSON, render lists, wire buttons — with
  no client framework and no build step.
- **Use instead:** a client app with rich local state (the Vue /
  React / Svelte cells); anything that must work before a
  multi-megabyte interpreter download finishes; a page whose Python
  needs packages Pyodide cannot ship.
- **Use-case:** `python-in-browser`.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).

## Pins

| What | Pin | Licence |
| --- | --- | --- |
| @pyscript/core | 0.7.31 (vendored `dist/`, at `assets/pyscript/`) | Apache-2.0 |
| Pyodide (interpreter, runtime fetch) | 314.0.2, pinned by URL in `pyscript.toml` | MPL-2.0 |
| vitest (dev, gate tooling) | 5.1.2 | MIT |
| jsdom (dev, gate tooling) | 31.3.0 | MIT |
| @biomejs/biome (dev, gate tooling) | 2.6.11 | MIT |

Vendored artefact sha256 (npm package `@pyscript/core@0.7.31`):

- `dist/core.js`: `e3c6992c6625630423d8e720ebba6cfe1d2ad7a9e4be7224a1e4a3c52edc8d07`
- `dist/core.css`: `4a3d70ab34376a646ccfc1216cd79b9c31e80bc3816e2496d2d4d0136e811165`
- npm tarball (`core-0.7.31.tgz`): `b2ca1a0c0956aebd990a7c8524cca1eb061444a8319a7264d2f31ef30bea276a`

## Gates

- wannier copy ×2 (`--defaults`; `account=ntranch` +
  `project_name=gate-probe`) and wannier verify ×2 exit 0.
- `pnpm install --frozen-lockfile` exits 0 in both renders (the
  lockfile covers dev tooling only and survives re-render under a
  different project name).
- Build step: none — recorded as "no build step by design".
- `pnpm test` (Vitest + jsdom): wiring assertions — the py script
  tag's src/config resolve to shipped files, the vendored core
  hashes match the record, `pyscript.toml`'s interpreter URL carries
  the pinned Pyodide version.
- `pnpm lint` (Biome over the authored JS/JSON; the vendored dist is
  excluded by path).
- scip-typescript index over the render: index produced, no errors.
- `python3 -m py_compile` on `main.py` and `pairing/server.py`, and
  the CPython unit battery (`tests/test_main.py`: the payload
  mapping plus the TOML pin) passes.
- Employer-name grep over the cell = 0 hits in authored files
  (vendored-dist hits, if any, are enumerated separately).

- **Licence:** payload code Apache-2.0; PyScript is Apache-2.0.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`. Pairing contract:
`docs/PAIRING.md`.
