# Framework choice — Angular for the web frontend

Why this cell is Angular, and the evidence behind its pins.
Angular deviates from the Vite-shaped cells by necessity: it has
its own CLI and build system (`@angular/build`), and this cell
uses that system rather than forcing Angular onto Vite. Every
deviation from the CELL-SPEC shape is recorded below with its
evidence.

## Version and licence evidence

- **Angular 22, MIT.** `@angular/core` latest is **22.3.3**
  (coordinator-verified against the npm registry on 2026-12-15;
  re-verified by this lane with `npm view @angular/core version`
  → `22.3.3` on 2026-12-15). This corrects the Phase 1 tracker,
  which said Angular 21 — upstream moved to 22. The Angular
  repository (angular/angular) is MIT-licensed.
- **Aligned-version pin: 22.3.0 for every `@angular/*` package.**
  The brief requires all Angular packages at one exact aligned
  version. The registry shows the patch lines are skewed:
  `@angular/core`, `@angular/common`, `@angular/compiler`,
  `@angular/compiler-cli`, `@angular/platform-browser` publish
  22.3.0 / 22.3.2 / 22.3.3 (no 22.3.1), while `@angular/cli` and
  `@angular/build` publish 22.3.0 / 22.3.1 (no 22.3.2 / 22.3.3) —
  `npm view <pkg> versions` on 2026-12-15. The newest version
  present for **every** Angular package in the cell is therefore
  **22.3.0**, and that is the pin for `@angular/common`,
  `@angular/compiler`, `@angular/core`,
  `@angular/platform-browser`, `@angular/build`, `@angular/cli`,
  and `@angular/compiler-cli` alike. No range was widened; the
  skew is upstream's, and the alignment is exact.
- **TypeScript 6.0.3 — peer-range-bound, not the estate's
  7.0.2.** `npm view @angular/compiler-cli@22.3.0
  peerDependencies` → `typescript: '>=6.0 <6.1'` (and
  `@angular/compiler: '22.3.0'`); `@angular/build@22.3.0`
  declares the same TypeScript peer range. The newest stable
  release inside `>=6.0 <6.1` is **6.0.3** (`npm view typescript
  versions`, 2026-12-15). TypeScript 7.0.2 is outside the range
  and was **not** forced, per the brief.
- **Toolchain pins** (all exact, all read from the npm registry
  with `npm view <pkg> version` on 2026-12-15):
  - `rxjs` 7.8.2 — satisfies `@angular/common@22.3.0`'s peer
    range `rxjs: '^6.5.3 || ^7.4.0'`.
  - `tslib` 2.9.1 — satisfies `@angular/core`'s
    `tslib: '^2.3.0'` dependency.
  - `vitest` 5.1.2 — satisfies `@angular/build@22.3.0`'s peer
    range `vitest: '^4.0.8 || ^5.0.0'`; it is the test runner
    under the unit-test builder (below).
  - `jsdom` 31.3.0 — the unit-test builder's DOM environment.
  - `@biomejs/biome` 2.6.11 — the estate lint/format tool.

## Build / serve shape

- **Build:** `pnpm build` = `ng build` — the
  `@angular/build:application` builder declared in
  `angular.json`. There is no Vite config; Angular's builder is
  the framework's own esbuild-based pipeline. This is the
  cell's headline deviation from the Vite-shaped cells, and it
  is mandated by the framework.
- **Dev serve:** `pnpm dev` = `ng serve`
  (`@angular/build:dev-server`). `/api` is proxied to the Python
  tier at `http://127.0.0.1:8000` by `proxy.conf.json`, wired
  into the serve target in `angular.json` (`proxyConfig`).
- **Production serve:** `ng build` emits static assets
  (`dist/<project_name>/browser/`); the Python tier or a static
  host serves them same-origin with `/api` (contract in
  `docs/PAIRING.md`).
- **Tests — the unit-test builder is the battery.**
  `pnpm test` = `ng test`, running the
  `@angular/build:unit-test` builder (declared as the `test`
  target in `angular.json`) under Vitest 5.1.2. The spec
  (`src/app/items.service.spec.ts`) drives `ItemsService`
  through `HttpTestingController`: it asserts the request is
  `GET /api/items`, flushes a two-item payload, and asserts the
  mapped `Item[]`; a second test asserts a malformed payload is
  rejected; a third covers the pure `mapItems` mapper directly.
  This route was tried first and works in the render (gate
  evidence in the lane report), so the fallback (a standalone
  Vitest spec over the extracted mapper alone) was **not**
  needed — `mapItems` is still exported and unit-covered, but
  the battery is the framework's own test builder.
- **Lint/format:** `pnpm lint` = `biome check .`, with
  `biome.json`'s `files.includes` scoped to `src/**`. Reason:
  `angular.json` and the `tsconfig*.json` files are Angular-owned
  configuration whose formatting the Angular toolchain manages;
  Biome's formatter fights that layout (it would reformat the
  CLI's own files on every check). Everything the cell's authors
  write — all of `src/`, components, services, and specs — is
  fully Biome-checked: 2-space indent, single quotes, semicolons
  always. The scoping is by Biome's own include list, stated in
  `biome.json` itself, not by weakening any rule.
- **LSP of record:** ts_ls (no Angular-specific server is
  carried in Diver's live config; the Angular Language Service
  is an editor extension, not a Diver LSP entry).

## TS config

Angular's own three-file shape replaces the single CELL-SPEC
`tsconfig.json`: a root `tsconfig.json` (solution-style, with
`references`) plus `tsconfig.app.json` (app sources) and
`tsconfig.spec.json` (spec sources, `types: ["vitest/globals"]`
for the unit-test builder). Deviations from the CELL-SPEC
posture, all Angular-mandated:

- `module: "preserve"` in the root config (Angular's builder
  requirement) instead of `module: "ESNext"`; the spec config
  keeps `module: "ESNext"`. `moduleResolution: "bundler"` is
  kept, as specified.
- `experimentalDecorators: true` and `importHelpers: true` —
  required by Angular's decorator-based DI and the `tslib`
  helper route.
- Angular compiler options ride in the root config
  (`angularCompilerOptions` with `strictTemplates: true` and
  strict injection/input checks) — template type-checking is
  part of the build gate.
- Kept from the estate posture, unchanged: `strict: true`,
  `noUncheckedIndexedAccess: true`, `noImplicitOverride: true`,
  `skipLibCheck: true`, `isolatedModules: true`,
  `target: "ES2022"`.

## Other deviations

- **`pnpm-workspace.yaml` ships in the payload.** pnpm 12
  refuses to run dependency build scripts without approval
  (`ERR_PNPM_IGNORED_BUILDS`); the file carries the
  `allowBuilds` map for the four packages in Angular's tree
  that need install scripts (`@parcel/watcher`, `esbuild`,
  `lmdb`, `msgpackr-extract`), generated by
  `pnpm approve-builds --all` and checked in so
  `pnpm install --frozen-lockfile` is non-interactive.
- **No `zone.js`.** Angular 22's default change detection is
  zoneless; the application builder config carries
  `polyfills: []` and no zone polyfill is pinned.
- **`angular.json` is a `.jinja` template.** The Angular
  project key and the build output path carry
  `{{ project_name }}` so a re-render under a different name
  stays internally coherent (the `test`/`serve` buildTargets
  reference the same key).
