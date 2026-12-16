# svelte — JavaScript × Svelte web-frontend template

A wannier cell that renders a Svelte 5 + Vite + TypeScript
single-page app: an "items browser" whose typed client
(`src/api.ts`) fetches `GET /api/items` and whose root component
(`src/App.svelte`, written in the Svelte 5 runes idiom —
`$state` / `$effect`) renders the result. The Python pairing is a
FastAPI sketch (`pairing/server.py` in the payload) serving that
endpoint; in dev, Vite proxies `/api` to it.

## Decision tree

- **Use when:** the frontend is a client-rendered SPA and the team
  wants Svelte's compiled-component model — no virtual DOM, the
  framework mostly disappears into plain JS — with full
  TypeScript checking (`svelte-check`) in the build gate.
- **Use instead:** the frontend grows routing, server-side
  rendering, or full-stack needs → the SvelteKit cell; a Vue
  SFC SPA → the Vue cell; a React SPA → the React cell; a
  no-build progressive-enhancement page → the htmx or Alpine
  cells.

## Pins

| Package | Version |
| --- | --- |
| svelte | 5.61.1 |
| vite | 8.4.4 |
| @sveltejs/vite-plugin-svelte | 7.3.3 |
| typescript | 6.0.3 |
| svelte-check | 4.8.1 |
| vitest | 5.1.2 |
| @testing-library/svelte | 5.4.2 |
| jsdom | 31.3.0 |
| @biomejs/biome | 2.6.11 |

Runtime: Node.js >=22 <23; package manager `pnpm@12.29.0`
(`packageManager` pin + shipped `pnpm-lock.yaml`). LSP of record:
ts_ls plus svelte_ls (the Svelte language server, carried in
Diver's live config alongside ts_ls).

- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** wannier copy (defaults + named render) and verify;
  `pnpm install --frozen-lockfile` in both renders; `pnpm build`
  (`svelte-check --tsconfig ./tsconfig.json && vite build`);
  `pnpm test` (Vitest + @testing-library/svelte, fetch mocked);
  `pnpm lint` (`biome check .`); scip-typescript index over the
  default render.
- **Licence:** payload code Apache-2.0; Svelte is MIT (evidence:
  `docs/FRAMEWORK-CHOICE.md`).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`. Pairing
contract: `docs/PAIRING.md`.
