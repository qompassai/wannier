# Framework choice — Svelte for the web frontend

Why this cell is Svelte, and the evidence behind its pins.

## Version and licence evidence

- **Svelte 5.61.1, MIT.** Coordinator-verified against the npm
  registry on 2026-12-15 (Phase 2 fact sheet); re-verified by
  this lane with `npm view svelte version` → `5.61.1` and
  `npm view svelte license` → `MIT` on 2026-12-15.
- **Toolchain pins** (all exact, all read from the npm registry
  with `npm view` on 2026-12-15):
  - `vite` 8.4.4 (coordinator-verified; registry re-check
    agreed).
  - `@sveltejs/vite-plugin-svelte` 7.3.3 — peer range
    `vite: ^8.0.0-beta.7 || ^8.0.0`, `svelte: ^5.46.4`
    (`npm view @sveltejs/vite-plugin-svelte peerDependencies`);
    both pins satisfy it.
  - `svelte-check` 4.8.1 — peer range
    `svelte: ^4.0.0 || ^5.0.0`,
    `typescript: ^5.0.0 || ^6.0.0 || ^7.1.0`
    (`npm view svelte-check peerDependencies`).
  - `typescript` 6.0.3 — NOT the coordinator-verified current
    release (7.0.2). Constraint evidence: svelte-check 4.8.1's
    peer range admits the 5.x and 6.x lines and `^7.1.0`, but
    the current stable TypeScript is 7.0.2, which satisfies
    none of those ranges; the 7.1 line exists only as
    pre-releases (`7.1.0-beta`, `7.1.1-rc`, `7.2.0-dev.*` per
    `npm view typescript dist-tags` / `versions`, 2026-12-15),
    and the estate pins stable releases. 6.0.3 is the newest
    stable release inside the peer range (the same pin the Vue
    cell landed on, by its own Volar evidence). With 6.0.3
    pinned, `pnpm peers check` reports no issues and
    `svelte-check` runs clean (0 errors, 0 warnings) in the
    gate seat.
  - `vitest` 5.1.2 — peer range includes
    `vite: ^6.4.0 || ^7.0.0 || ^8.0.0` and `jsdom: *`
    (`npm view vitest peerDependencies`); both pins satisfy it.
  - `@testing-library/svelte` 5.4.2 — peer range
    `svelte: ^3 || ^4 || ^5`, `vite: *`, `vitest: *`; the
    Svelte 5 component-test pair with `jsdom` 31.3.0.
  - `@biomejs/biome` 2.6.11 — the estate lint/format tool.

## Build / serve shape

- **Build:** `pnpm build` =
  `svelte-check --tsconfig ./tsconfig.json && vite build`.
  Component + type checking is part of the build gate, not an
  optional extra: a type error fails the build before Vite
  bundles anything.
- **Idiom:** Svelte 5 runes — the root component holds its
  items in `$state` and loads them in `$effect` (with a
  cancellation flag on cleanup); no legacy `$:` reactive
  declarations, no Svelte 4 stores for component-local state.
- **Dev serve:** `pnpm dev` (Vite dev server). `/api` is
  proxied to the Python tier at `http://127.0.0.1:8000` (see
  `docs/PAIRING.md`).
- **Production serve:** `vite build` emits static assets
  (`dist/`); the Python tier or a static host serves them
  same-origin with `/api` (contract in `docs/PAIRING.md`).
- **Tests:** `pnpm test` = `vitest run` under jsdom;
  `@testing-library/svelte` renders `App.svelte` with `fetch`
  mocked and asserts the fetched items render (and that a
  failed fetch shows the alert path). The Vitest config sets
  `resolve.conditions: ['browser']`, which Svelte 5 requires
  under jsdom so the client (not server) build of Svelte is
  mounted.
- **Lint/format:** `pnpm lint` = `biome check .` — 2-space
  indent, single quotes, semicolons always. `*.svelte` files
  are scoped out of Biome by name in `biome.json` (deviation
  below); every other authored file is checked.
- **Supply-chain posture:** pnpm 12's default
  minimum-release-age policy rejects three of the pinned
  packages as too new on a fresh install. The payload
  therefore ships the `pnpm-workspace.yaml` pnpm itself
  generated, carrying `minimumReleaseAgeExclude` entries for
  exactly those three pins (`svelte@5.61.1`,
  `svelte-check@4.8.1`, `vite@8.4.4`) — the estate reviewed
  and pinned them, so the exclusion is deliberate, named, and
  per-package (the Vue cell's documented precedent).
- **LSP of record:** ts_ls plus **svelte_ls** (the Svelte
  language server) — Diver's live config carries
  `svelte_ls.lua` alongside `ts_ls.lua`; `.svelte` work goes
  through svelte_ls, plain TS through ts_ls.

## TS config

`tsconfig.json` follows the estate JS standard: `strict`,
`noUncheckedIndexedAccess`, `noImplicitOverride`,
`module: ESNext`, `moduleResolution: bundler` (the
Vite-mandated resolution mode). No deviations.

## Deviations

Two, both evidence-backed:

1. **TypeScript 6.0.3 instead of 7.0.2** — svelte-check
   4.8.1's peer range (`^5.0.0 || ^6.0.0 || ^7.1.0`) excludes
   the current stable 7.0.2, and the 7.1 line is
   pre-release-only; 6.0.3 is the newest stable release the
   toolchain accepts. This is the spec's named case (pin the
   newest compatible version, record the constraint); no
   range was widened and every other coordinator pin stands
   as issued.
2. **`*.svelte` scoped out of Biome by name** — Biome
   2.6.11's Svelte support reads only the `<script>` block:
   it cannot see markup references, so it reports every
   `$state` variable used in the template as
   `lint/correctness/noUnusedVariables`, and its embedded
   formatter de-indents the script block out of the Svelte
   idiom (both reproduced in the gate seat on
   `src/App.svelte`). Component correctness is gated by
   `svelte-check` inside `pnpm build` instead — the
   framework's own checker, at 0 errors / 0 warnings.
