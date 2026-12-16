# Framework choice — htmx for the template bridge

Why this cell is htmx, and the shape it ships in.

- **Version + licence evidence.** `htmx.org` 2.0.11, licence 0BSD
  (Zero-Clause BSD), read from the npm registry on 2026-12-15
  (`npm view htmx.org@2.0.11 version license`: `version = '2.0.11'`,
  `license = '0BSD'`; tarball
  `https://registry.npmjs.org/htmx.org/-/htmx.org-2.0.11.tgz`). The
  package's own `LICENSE` file carries the Zero-Clause BSD text:
  permission to use, copy, modify, and/or distribute for any purpose
  with or without fee, software provided "as is". Coordinator Phase 2
  verified the same facts against npm.
- **The vendoring decision.** htmx has no build step: the framework
  is one file. The artefact was obtained from the npm package
  (`npm pack htmx.org@2.0.11`) and `dist/htmx.min.js` is vendored
  verbatim at `template/assets/htmx.min.js`. Pin evidence — sha256 of
  the vendored file:
  `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.
  The page loads htmx from that local asset, never a CDN: estate
  templates are self-contained. `package.json` carries NO runtime
  dependency — the vendored file is the runtime. `package.json`
  exists for the gate tooling only, and `pnpm-lock.yaml` covers that
  dev tooling only (vitest 5.1.2, jsdom 31.3.0, @biomejs/biome
  2.6.11 — all exact pins; jsdom's pin is the current release the
  coordinator's table left to the cell, recorded here).
- **Build/serve shape.** Build: none, by design. Serve: static — any
  server that can return the full page, the fragment, and the static
  assets implements the cell; the reference pairing is a Python
  template stack (see PAIRING.md). There is no dev-server or bundler
  surface to configure.
- **Why htmx fits.** Interactivity is declared in HTML attributes
  (`hx-get`, `hx-target`, `hx-swap`, `hx-trigger`) and the server
  answers with HTML fragments, so a template stack gains dynamic
  regions without a client app, a JSON API, or a second rendering
  language.

## Deviations from CELL-SPEC

- **No bundler.** The spec's buildable-cell assumptions (bundler
  module resolution, a `pnpm build` gate) do not apply: there is
  nothing to bundle. The gate battery records "no build step by
  design" in place of a build gate.
- **No tsconfig; plain JS by nature.** htmx is attribute-driven and
  the framework ships as a single plain-JS file; the only authored
  JS in the cell is the test suite and the Vitest config. The cell
  therefore ships `jsconfig.json` (strict posture, `checkJs: false`)
  for editor/indexer orientation instead of a `tsconfig.json`, and
  takes no TypeScript dependency. TS posture, stated plainly: htmx
  cells are plain JS by nature.
- **Lint scope.** `pnpm lint` is `biome check .`, scoped by
  `biome.json` to the authored JS/JSON files; the vendored
  `assets/htmx.min.js` is excluded by name (it is a pinned artefact,
  not authored code), and HTML is outside Biome's check scope here.
- **Not this cell:** a client-rendered SPA (Vue/React/Svelte cells);
  a JSON API consumed by a separate frontend; any page whose state
  lives on the client.
