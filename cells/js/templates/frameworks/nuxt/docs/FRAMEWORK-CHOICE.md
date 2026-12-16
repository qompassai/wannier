# Framework choice — Nuxt for the full-stack Vue frontend

Why this cell is Nuxt, and the evidence behind its pins.

## Version and licence evidence

- **Nuxt 4.7.1, MIT.** Coordinator-verified against the npm
  registry on 2026-12-15 (Phase 2 fact sheet); re-verified by
  this lane with `npm view nuxt@4.7.1 license` → `MIT` on
  2026-12-15.
- **Vue 3.5.47, MIT (resolved).** Nuxt 4.7.1 declares
  `dependencies.vue: ^3.5.46` (`npm view nuxt@4.7.1
  dependencies.vue`); the shipped `pnpm-lock.yaml` resolves that
  range to **3.5.47** (lockfile snapshot `vue@3.5.47`), the same
  Vue release the Vue cell pins directly.
- **Toolchain pins** (all exact):
  - `typescript` 6.0.3 — NOT the coordinator-verified current
    release (7.0.2). Constraint evidence: with 7.0.2 pinned,
    `pnpm peers check` in the boot project reported one unmet
    peer — `@volar/typescript@2.4.33` and
    `@volar/language-service@2.4.33` (transitive through
    `vue-tsc` 3.4.2) want `typescript: <7`. 6.0.3 is the newest
    release below 7 (`npm view "typescript@<7" version`,
    2026-12-15); with it, `pnpm peers check` reports no issues
    and `pnpm typecheck` (`nuxt typecheck`, vue-tsc) passes.
    This is the same Volar constraint the Vue cell recorded;
    no range was widened.
  - `vue-tsc` 3.4.2 — the typechecker `nuxt typecheck` drives.
  - `vitest` 5.1.2 — tests the pure `parseItems` parser
    (3 cases: well-formed mapping, malformed-entry dropping,
    non-array rejection).
  - `@biomejs/biome` 2.6.11 — the estate lint/format tool.

## Build / serve shape

- **Build:** `pnpm build` = `nuxt build` — Vite client + server
  builds and a Nitro server bundle under `.output/`.
- **Typecheck:** `pnpm typecheck` = `nuxt typecheck`
  (vue-tsc over the generated `.nuxt/tsconfig.json` project).
- **Dev serve:** `pnpm dev` (Nuxt dev server). Nitro's dev
  proxy forwards `/api` to the Python tier at
  `http://127.0.0.1:8000` (see `docs/PAIRING.md`).
- **Production serve:** `node .output/server/index.mjs` — the
  Nitro server renders pages and reaches the Python tier
  server-to-server via `runtimeConfig.apiBase` (override with
  the `NUXT_API_BASE` env var). A static variant
  (`nuxt generate`) is documented in `docs/PAIRING.md`.
- **Tests:** `pnpm test` = `vitest run` over
  `tests/items.test.ts`.
- **Lint/format:** `pnpm lint` = `biome check .` — 2-space
  indent, single quotes, semicolons always. The config excludes
  `**/*.vue`: Biome analyses the `<script>` block of an SFC
  without the `<template>`, so it reports template-consumed
  bindings as unused (reproduced in the boot project:
  `noUnusedVariables` on `error` and `items` in
  `app/pages/index.vue`). SFCs are instead checked whole by
  `nuxt typecheck` / vue_ls. This follows the Svelte cell's
  precedent of excluding its SFC extension from Biome.
- **Supply-chain posture:** the payload ships a
  `pnpm-workspace.yaml` with two deliberate, per-package
  settings:
  - `allowBuilds: { esbuild: true }` — without it the install
    ends `ERR_PNPM_IGNORED_BUILDS` for `esbuild@0.28.2` (the
    Angular cell's precedent cure); with it, esbuild's build
    script runs and the install is clean.
  - `minimumReleaseAgeExclude` for exactly
    `@vue/language-core@3.4.2` and `vue-tsc@3.4.2` — the two
    pins pnpm 12's default minimum-release-age policy flags as
    too new; pnpm itself generated these entries during the
    first boot install, and the estate reviewed and kept them
    named per-package, never a blanket policy relaxation.
- **LSP of record:** ts_ls plus **vue_ls** — Diver's live config
  carries `vue_ls.lua` alongside `ts_ls.lua`; SFC-aware work
  goes through vue_ls, plain TS through ts_ls.

## TS config

`tsconfig.json` extends `./.nuxt/tsconfig.json` — the
framework-mandated variant (Nuxt generates the base config in
`nuxt prepare`; the spec's plain-config shape does not apply to
a Nuxt project) — and adds the estate strict flags on top:
`strict`, `noUncheckedIndexedAccess`, `noImplicitOverride`.

## Deviations

- **TypeScript 6.0.3 instead of 7.0.2** — the Volar `<7` peer
  constraint above; evidence-backed, per the spec's named case.
- **`nitro.devProxy`, not top-level `devProxy`** — the prior
  lane's boot config used the top-level key; `pnpm typecheck`
  rejected it (`error TS2353: 'devProxy' does not exist in type
  'NuxtConfigInput'`, reproduced in the boot project). In Nuxt 4
  the dev proxy is Nitro configuration, so the payload sets
  `nitro.devProxy` with the same `/api` → `http://127.0.0.1:8000`
  mapping; typecheck passes and the dev topology is unchanged.
- **Biome excludes `**/*.vue`** — rationale above (Svelte-cell
  precedent); SFC checking moves to vue-tsc / vue_ls, it is not
  dropped.
- **Execution-risk stop:** the prior lane stopped on an
  execution-risk flag while processing this seat; the
  coordinator's D25 go-ahead (both instances pre-named) cleared
  this replacement lane to execute and process the seat's
  content, and work resumed under it.
