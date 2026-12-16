# angular — JavaScript × Angular web-frontend template

A wannier cell that renders a minimal Angular 22 + TypeScript
single-page app on Angular's own CLI/build system: an "items
browser" whose standalone root component renders the result of a
typed `GET /api/items` call made by an injectable `ItemsService`
(`HttpClient`). The Python pairing is a Django REST framework
sketch (`pairing/server.py` in the payload) serving that endpoint;
in dev, `ng serve` proxies `/api` to it via `proxy.conf.json`.

## Decision tree

- **Use when:** the frontend is a client-rendered SPA and the team
  wants Angular's full framework shape — dependency injection,
  RxJS-typed HTTP, strict template checking — with the framework's
  own build/test toolchain (`@angular/build`) rather than a
  hand-rolled Vite setup.
- **Use instead:** a React SPA → the React cell; a Vue SPA → the
  Vue cell; a compiled-to-JS component app → the Svelte cell; a
  no-build progressive-enhancement page → the htmx or Alpine
  cells; a server-rendered/full-stack app → the Next or Nuxt
  cells.

## Pins

| Package | Version |
| --- | --- |
| @angular/core (and every other `@angular/*` package in the cell) | 22.3.0 |
| @angular/cli | 22.3.0 |
| @angular/build | 22.3.0 |
| @angular/compiler-cli | 22.3.0 |
| typescript | 6.0.3 |
| rxjs | 7.8.2 |
| tslib | 2.9.1 |
| vitest | 5.1.2 |
| jsdom | 31.3.0 |
| @biomejs/biome | 2.6.11 |

Runtime: Node.js >=22 <23; package manager `pnpm@12.29.0`
(`packageManager` pin + shipped `pnpm-lock.yaml`). LSP of record:
ts_ls. All `@angular/*` packages are pinned at the one aligned
version 22.3.0 — the newest version that exists for every Angular
package in the cell (the runtime packages' latest is 22.3.3 and
the CLI/build packages' latest is 22.3.1, with no single newer
version common to both; evidence in `docs/FRAMEWORK-CHOICE.md`).
TypeScript 6.0.3 is the newest release inside
`@angular/compiler-cli`'s peer range `>=6.0 <6.1`; TypeScript
7.0.2 is excluded by that range and is not forced.

- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** wannier copy (defaults + named render) and verify;
  `pnpm install --frozen-lockfile` in both renders; `pnpm build`
  (`ng build`); `pnpm test` (`ng test` — the
  `@angular/build:unit-test` builder under Vitest, service spec
  via `HttpTestingController`); `pnpm lint` (`biome check .`,
  scoped to `src/` by `biome.json`); scip-typescript index over
  the default render's `src/`.
- **Licence:** payload code Apache-2.0; Angular is MIT (evidence:
  `docs/FRAMEWORK-CHOICE.md`).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`. Pairing
contract: `docs/PAIRING.md`.
