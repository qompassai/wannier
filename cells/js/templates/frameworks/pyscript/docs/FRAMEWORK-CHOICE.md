# Framework choice — PyScript for Python in the browser

Why this cell is PyScript, and the shape it ships in.

## Version faces (both recorded, per the brief)

PyScript carries two version faces, and this cell records both:

- **npm face — the pin of record.** `@pyscript/core` **0.7.31**,
  licence **Apache-2.0**, read from the npm registry on 2026-12-15
  (`npm view @pyscript/core@0.7.31 version license`:
  `version = '0.7.31'`, `license = 'APACHE-2.0'`; tarball
  `https://registry.npmjs.org/@pyscript/core/-/core-0.7.31.tgz`,
  sha256 `b2ca1a0c0956aebd990a7c8524cca1eb061444a8319a7264d2f31ef30bea276a`). The package's own `LICENSE` file is the
  Apache-2.0 text, and its `package.json` names the same licence and
  the upstream repo `github.com/pyscript/pyscript`. `latest` dist-tag
  on npm is 0.7.31. Coordinator Phase 2 verified the same facts.
- **GitHub release face.** The upstream `pyscript/pyscript` release
  line is CalVer: the latest release at research time (2026-12-15)
  is **2026.7.3** (GitHub API, `repos/pyscript/pyscript/releases/latest`:
  tag `2026.7.3`, published 2026-07-29). That is the line the
  pyscript.net CDN serves (`/releases/<version>/core.js`). The two
  faces are the same project on two cadences; this cell pins the
  npm face because the estate vendors from npm and the gate tooling
  is npm-shaped.

## The vendoring decision

PyScript has no build step: the framework is its `dist/` output.
The artefact was obtained from the npm package (`npm pack
@pyscript/core@0.7.31`) and the package's **whole `dist/` directory
(55 files) is vendored verbatim** at `template/assets/pyscript/`,
because `dist/core.js` loads its sibling chunks (the `py-*`,
`codemirror-*`, `toml-*` modules) by relative URL — vendoring only
`core.js` + `core.css` would ship a broken page. Pin evidence —
sha256 of the two entry artefacts the page names directly:

- `dist/core.js`: `e3c6992c6625630423d8e720ebba6cfe1d2ad7a9e4be7224a1e4a3c52edc8d07`
- `dist/core.css`: `4a3d70ab34376a646ccfc1216cd79b9c31e80bc3816e2496d2d4d0136e811165`

The page loads the core from that local asset, never a CDN, per the
package's own documented usage (`<link rel="stylesheet"
href="dist/core.css">` + `<script type="module" src="dist/core.js">`
in the package README). Estate templates are self-contained.
`package.json` carries NO runtime dependency — the vendored dist is
the runtime. `package.json` exists for the gate tooling only, and
`pnpm-lock.yaml` covers that dev tooling only (vitest 5.1.2, jsdom
31.3.0, @biomejs/biome 2.6.11 — all exact pins).

## The interpreter pin (the one runtime fetch, stated honestly)

PyScript's core does not contain a Python interpreter. At page
runtime it loads one — Pyodide by default — from a CDN. **That
network fetch is the framework's own design, not a cell defect**;
what the cell controls is that the fetch is pinned exactly, never
floating:

- `@pyscript/core` 0.7.31 depends on `polyscript` `^0.20.16`. In
  polyscript 0.20.16's `esm/interpreter/pyodide.js`, the default
  interpreter module is
  `(version = '314.0.2') => https://cdn.jsdelivr.net/pyodide/v${version}/full/pyodide.mjs`
  — so the release this core pairs with by default is **Pyodide
  314.0.2**. The pinned URL was verified live on 2026-12-15
  (`curl -sI https://cdn.jsdelivr.net/pyodide/v314.0.2/full/pyodide.mjs`
  → HTTP 200).
- `template/pyscript.toml` therefore pins the fully qualified URL:
  `interpreter = "https://cdn.jsdelivr.net/pyodide/v314.0.2/full/pyodide.mjs"`
  (the config's `interpreter` option accepts a version or a fully
  qualified URL; the URL form leaves nothing to resolve). Pyodide
  itself is MPL-2.0.
- The same polyscript build pairs MicroPython at `1.28.0-6`
  (`esm/interpreter/micropython.js`); see PAIRING.md for the variant.

## Build/serve shape

Build: none, by design. Serve: static — any server that can return
the page, `main.py`, `pyscript.toml`, the vendored assets, and the
JSON endpoint implements the cell; the reference pairing is Django
(see PAIRING.md). There is no dev-server or bundler surface to
configure.

## Why PyScript fits

The page's logic is written in the same language as the server that
feeds it: `main.py` fetches `/api/items` with the `pyscript`
module's `fetch`, validates/maps the payload with a pure function,
and renders with the DOM API. For Python teams and Python-shaped
data work (the payload mapping is ordinary typed Python), that
removes the second frontend language entirely.

## Deviations from CELL-SPEC

- **No bundler.** The spec's buildable-cell assumptions (bundler
  module resolution, a `pnpm build` gate) do not apply: there is
  nothing to bundle. The gate battery records "no build step by
  design" in place of a build gate.
- **No tsconfig; plain JS by nature.** The cell's authored code is
  Python plus HTML/TOML; the only authored JS is the test suite and
  the Vitest config. The cell therefore ships `jsconfig.json`
  (strict posture, `checkJs: false`) for editor/indexer orientation
  instead of a `tsconfig.json`, and takes no TypeScript dependency.
- **Lint scope.** `pnpm lint` is `biome check .`, scoped by
  `biome.json` to the authored JS/JSON files; the vendored
  `assets/pyscript/**` dist is excluded by path (it is a pinned
  artefact, not authored code), and HTML/Python are outside Biome's
  check scope here.
- **Python battery added.** Beyond the spec's Vitest battery, the
  cell carries `tests/test_main.py` (CPython `unittest`): it imports
  `main.py` with the `pyscript` module stubbed and unit-tests the
  payload mapping, and parses `pyscript.toml` with `tomllib` to
  check the interpreter pin. `main.py`'s browser-only imports are
  guarded precisely so this import works.
- **Vendored-hash check location.** The Vitest battery checks the
  vendored hashes against constants in `tests/pyscript.test.js`
  that mirror this file (a render does not contain the cell's
  `docs/`); the coordinator's gate greps this file, the cell
  README, and the test for the same values.
- **Not this cell:** a latency-sensitive page (the interpreter
  download dominates first paint); offline-first use; a client app
  with rich local state (Vue/React/Svelte cells).
