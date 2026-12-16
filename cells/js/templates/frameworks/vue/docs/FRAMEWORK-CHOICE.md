# Framework choice — Vue for the web frontend

Why this cell is Vue, and the evidence behind its pins.

## Version and licence evidence

- **Vue 3.5.47, MIT.** Coordinator-verified against the npm
  registry on 2026-12-15 (Phase 2 fact sheet); re-verified by this
  lane with `npm view vue version` → `3.5.47` on 2026-12-15. The
  Vue core repository (vuejs/core) is MIT-licensed.
- **Toolchain pins** (all exact, all read from the npm registry
  with `npm view <pkg> version` on 2026-12-15):
  - `vite` 8.4.4 (coordinator-verified; registry re-check agreed).
  - `@vitejs/plugin-vue` 6.1.1 — peer range
    `vue: ^3.2.25 || ^3.6.0-rc.15`,
    `vite: ^5.0.0 || ^6.0.0 || ^7.0.0 || ^8.0.0`
    (`npm view @vitejs/plugin-vue peerDependencies`); both pins
    satisfy it.
  - `vue-tsc` 3.4.2 — peer range `typescript: >=5.0.0`
    (`npm view vue-tsc peerDependencies`).
  - `typescript` 6.0.3 — NOT the coordinator-verified current
    release (7.0.2). Constraint evidence: vue-tsc 3.4.2's own peer
    range (`>=5.0.0`) admits 7.0.2, but its transitive
    `@volar/typescript` / `@volar/language-service` 2.4.33 declare
    `typescript: <7`, and the failure reproduces: with 7.0.2
    pinned, `pnpm peers check` reports the unmet peer and
    `vue-tsc` dies with `ERR_PACKAGE_PATH_NOT_EXPORTED`
    (`typescript/lib/tsc` is not exported by the TS 7 package).
    6.0.3 is the newest release below 7 (`npm view "typescript@<7"
    version`, 2026-12-15); with it, `pnpm peers check` is clean
    and the full build gate passes.
  - `vitest` 5.1.2 — peer range includes
    `vite: ^6.4.0 || ^7.0.0 || ^8.0.0` and `jsdom: *`
    (`npm view vitest peerDependencies`); both pins satisfy it.
  - `@vue/test-utils` 2.6.0, `jsdom` 31.3.0 — the Vitest
    component-test pair.
  - `@biomejs/biome` 2.6.11 — the estate lint/format tool.

## Build / serve shape

- **Build:** `pnpm build` = `vue-tsc --noEmit && vite build`.
  Type-checking is part of the build gate, not an optional extra:
  a type error fails the build before Vite bundles anything.
- **Dev serve:** `pnpm dev` (Vite dev server). `/api` is proxied
  to the Python tier at `http://127.0.0.1:8000` (see
  `docs/PAIRING.md`).
- **Production serve:** `vite build` emits static assets
  (`dist/`); the Python tier or a static host serves them
  same-origin with `/api` (contract in `docs/PAIRING.md`).
- **Tests:** `pnpm test` = `vitest run` under jsdom;
  `@vue/test-utils` mounts `App.vue` with `fetch` mocked and
  asserts the fetched items render (and that a failed fetch shows
  the alert path).
- **Lint/format:** `pnpm lint` = `biome check .` — 2-space
  indent, single quotes, semicolons always.
- **Supply-chain posture:** pnpm 12's default minimum-release-age
  policy rejects three of the pinned packages as too new
  (`ERR_PNPM_MINIMUM_RELEASE_AGE_VIOLATION` on a frozen install —
  reproduced in the gate seat). The payload therefore ships the
  `pnpm-workspace.yaml` pnpm itself generated, carrying
  `minimumReleaseAgeExclude` entries for exactly those three
  pins (`@vue/language-core@3.4.2`, `vite@8.4.4`,
  `vue-tsc@3.4.2`) — the estate reviewed and pinned them, so the
  exclusion is deliberate, named, and per-package.
- **LSP of record:** ts_ls plus **vue_ls** (the Vue language
  server) — Diver's live config carries `vue_ls.lua` alongside
  `ts_ls.lua`; SFC-aware work goes through vue_ls, plain TS
  through ts_ls.

## TS config

`tsconfig.json` follows the estate JS standard: `strict`,
`noUncheckedIndexedAccess`, `noImplicitOverride`,
`module: ESNext`, `moduleResolution: bundler` (the Vite-mandated
resolution mode). No deviations.

## Deviations

One, evidence-backed: **TypeScript 6.0.3 instead of 7.0.2** —
the Vue toolchain (vue-tsc / Volar) rejects TS 7, per the
constraint evidence above. This is the spec's named case (pin the
newest compatible version, record the constraint); no range was
widened and every other coordinator pin stands as issued.
