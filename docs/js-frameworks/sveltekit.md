# Framework choice — SvelteKit for the full-stack web tier

Why this cell is SvelteKit, and the evidence behind its pins.

## Version and licence evidence

- **SvelteKit 3.5.3, MIT; Svelte 5.61.1, MIT.**
  Coordinator-verified against the npm registry on 2026-12-15
  (Phase 2 fact sheet); re-verified by this lane with
  `npm view @sveltejs/kit version license` → `3.5.3` / `MIT`
  and `npm view svelte version license` → `5.61.1` / `MIT` on
  2026-12-15.
- **Toolchain pins** (all exact, all read from the npm registry
  with `npm view` on 2026-12-15):
  - `@sveltejs/adapter-node` 6.0.7 (MIT) — peer range
    `@sveltejs/kit: ^3.0.0-next.0`, satisfied by kit 3.5.3. The
    Node adapter is the estate's serve shape for a
    meta-framework cell: a self-contained Node server
    (`node build`) with no platform vendor lock-in.
  - `@sveltejs/vite-plugin-svelte` 7.3.3 (MIT) — peer ranges
    `vite: ^8.0.0-beta.7 || ^8.0.0`, `svelte: ^5.46.4`; kit
    3.5.3 itself declares the peer
    `@sveltejs/vite-plugin-svelte: ^7.0.0`. 7.3.3 satisfies
    all three.
  - `vite` 8.4.4 (coordinator-verified) — kit 3.5.3's peer
    range is `vite: ^8.0.12`; 8.4.4 satisfies it, as does
    vitest 5.1.2's peer range
    `vite: ^6.4.0 || ^7.0.0 || ^8.0.0`.
  - `svelte-check` 4.8.1 (MIT) — peer ranges
    `svelte: ^4.0.0 || ^5.0.0`,
    `typescript: ^5.0.0 || ^6.0.0 || ^7.1.0`; both pins
    satisfy it.
  - `typescript` 6.0.3 — NOT the coordinator-verified current
    release (7.0.2). Constraint evidence: kit 3.5.3's peer
    range is `typescript: ^6.0.0 || ^7.1.0` and svelte-check
    4.8.1's is `^5.0.0 || ^6.0.0 || ^7.1.0`; the registry's
    newest release is 7.0.2, which is in neither range (no
    7.1.x exists yet), so 7.0.2 was not forced. 6.0.3 is the
    newest release inside `^6.0.0` and satisfies both peers.
  - `vitest` 5.1.2 (coordinator-verified).
  - `@biomejs/biome` 2.6.11 — the estate lint/format tool.

## Build / serve shape

- **Configuration (Kit 3 shape):** there is no
  `svelte.config.js` — SvelteKit 3 removed it
  (`config_file_unsupported`: "Please pass configuration via
  the `sveltekit(...)` plugin in your Vite config", reproduced
  by this lane when `svelte-kit sync` met a config file).
  The adapter is passed in `vite.config.ts`:
  `sveltekit({ adapter: adapter() })`, per the plugin's own
  documented shape in `@sveltejs/kit` 3.5.3.
- **Prepare:** `pnpm install` runs the `prepare` script,
  `svelte-kit sync`, which generates `.svelte-kit/` (ambient
  types, the generated tsconfig the root `tsconfig.json`
  extends, and route `$types`).
- **Build:** `pnpm build` = `svelte-kit sync &&
  svelte-check --tsconfig ./tsconfig.json && vite build`.
  Type-checking is part of the build gate (the Vue cell's
  precedent: a type error fails the build before Vite bundles
  anything). `vite build` emits the adapter-node server into
  `build/`.
- **Production serve:** `pnpm start` = `node build` — the
  adapter-node server, listening on `PORT` (default 3000) /
  `HOST`. This is a real long-lived Node tier, not static
  output: it runs the server loads and can
  carry kit endpoints.
- **Dev serve:** `pnpm dev` (Vite dev server). Server-side
  loads call the Python API directly at `API_BASE`; there is
  no dev proxy in this cell — the BFF topology (see
  `docs/PAIRING.md`) makes the browser talk only to kit's own
  origin.
- **Tests:** `pnpm test` = `vitest run` (node environment).
  `src/lib/api.test.ts` drives the load's data path with a
  mocked fetch: it asserts the request URL, the mapped items,
  the client's non-2xx throw, and the load's error path.
- **Lint/format:** `pnpm lint` = `biome check .` — 2-space
  indent, single quotes, semicolons always.
- **LSP of record:** ts_ls plus **svelte_ls** (the Svelte
  language server) — Diver's live config carries `svelte_ls.lua`
  alongside `ts_ls.lua`; `.svelte` component work goes through
  svelte_ls / svelte-check, plain TS through ts_ls.

## TS config

Kit 3 shape: the root `tsconfig.json` extends the framework's
built-in configuration via `"extends": "$app/tsconfig"`
(kit's `tsconfig_extends_missing` guidance, reproduced by
this lane — Kit 3 no longer generates
`.svelte-kit/tsconfig.json` for the root config to extend).
The built-in config carries the `$lib` / `$env` aliases and
ambient types; on top of it the cell keeps the estate
posture: `strict`, `noUncheckedIndexedAccess`,
`noImplicitOverride`, `module: ESNext`,
`moduleResolution: bundler`. The structural deviation from
the CELL-SPEC's single static tsconfig is the `extends`
itself — mandated by SvelteKit, named here rather than
hidden.

## Deviations

- **The load is a server load (`+page.server.ts`), not the
  brief's universal load (`+page.ts`).** A universal load
  runs in the browser during client-side navigation, so
  SvelteKit's build guard forbids it from importing private
  env — reproduced by this lane: the client build fails
  with `server_only_import` ("Cannot import
  `$app/env/private` into code that runs in the browser")
  on the chain `+page.ts → #lib/api.ts →
  $app/env/private`. The server load is also the
  BFF-correct shape: the load never runs in the browser,
  the Python API is only ever called from the kit server,
  and the typed client lives in `src/lib/server/` (kit's
  server-only directory) so a future client-side import of
  it fails at build time instead of leaking. The load's
  data path — typed client, load-event `fetch`, items +
  error result — is unchanged, and the test drives exactly
  that path.

- **`$lib` is `#lib`, and `$env/dynamic/private` is
  `$app/env/private` declared in `src/env.ts`.** SvelteKit 3
  removed both Kit 2 module idioms the lane brief's example
  layout named: the build error is explicit
  (`module_removed_lib`: "`$lib` has been removed. Use
  `#lib` instead", reproduced by this lane), and kit 3.5.3's
  type declarations no longer declare `$env/*` modules at
  all — environment variables are declared with
  `defineEnvVars` in `src/env.ts` (`@sveltejs/kit/env`) and
  imported as named exports from `$app/env/private`
  (server-only) / `$app/env/public`. The cell follows the
  framework: `#lib/*` is wired through the `imports` field
  of `package.json` (`./src/lib/*`), `API_BASE` is declared
  in `src/env.ts` as a non-static (runtime-read) private
  variable whose schema supplies the
  `http://127.0.0.1:8000` default, and `src/lib/api.ts`
  imports it from `$app/env/private`. File locations are
  exactly as briefed; only the module specifiers moved to
  the framework's current shape.

- **No `svelte.config.js`; config lives in `vite.config.ts`**
  — SvelteKit 3 removed the config file (evidence above).
  The lane brief's example layout named `svelte.config.js`
  (the Kit 2 shape); the framework's current release makes
  that file an error, so the cell follows the framework and
  records it here.
- **`pnpm-workspace.yaml` ships in the payload.** pnpm 12's
  default minimum-release-age policy flags three of the
  pinned packages as too new; the file carries
  `minimumReleaseAgeExclude` entries for exactly those three
  pins (`svelte-check@4.8.1`, `svelte@5.61.1`, `vite@8.4.4`),
  generated by pnpm during the gate install — the estate
  reviewed and pinned them, so the exclusion is deliberate,
  named, and per-package (the Vue cell's precedent).

- **TypeScript 6.0.3 instead of 7.0.2** — peer-range-bound by
  kit and svelte-check, per the constraint evidence above.
  No range was widened; every other coordinator pin stands
  as issued.
- **tsconfig extends the kit-generated config** — see TS
  config above.
