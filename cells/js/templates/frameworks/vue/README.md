# vue — JavaScript × Vue web-frontend template

A wannier cell that renders a Vue 3 + Vite + TypeScript single-page
app: an "items browser" whose typed client (`src/api.ts`) fetches
`GET /api/items` and whose root component (`src/App.vue`,
`<script setup lang="ts">`) renders the result. The Python pairing
is a Flask sketch (`pairing/server.py` in the payload) serving that
endpoint; in dev, Vite proxies `/api` to it.

## Decision tree

- **Use when:** the frontend is a client-rendered SPA (or a Vue
  island mounted in a server-rendered page — see
  `docs/PAIRING.md`) and the team wants Vue's SFC model with full
  TypeScript checking (`vue-tsc`) in the build gate.
- **Use instead:** a server-rendered / full-stack Vue app → the Nuxt
  cell; a no-build progressive-enhancement page → the htmx or
  Alpine cells; a React SPA → the React cell; a compiled-to-JS
  component app → the Svelte cell.

## Pins

| Package | Version |
| --- | --- |
| vue | 3.5.47 |
| vite | 8.4.4 |
| @vitejs/plugin-vue | 6.1.1 |
| typescript | 6.0.3 |
| vue-tsc | 3.4.2 |
| vitest | 5.1.2 |
| @vue/test-utils | 2.6.0 |
| jsdom | 31.3.0 |
| @biomejs/biome | 2.6.11 |

Runtime: Node.js >=22 <23; package manager `pnpm@12.29.0`
(`packageManager` pin + shipped `pnpm-lock.yaml`). LSP of record:
ts_ls plus vue_ls (the Vue language server, carried in Diver's live
config alongside ts_ls).

- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** wannier copy (defaults + named render) and verify;
  `pnpm install --frozen-lockfile` in both renders; `pnpm build`
  (`vue-tsc --noEmit && vite build`); `pnpm test` (Vitest +
  @vue/test-utils, fetch mocked); `pnpm lint` (`biome check .`);
  scip-typescript index over the default render.
- **Licence:** payload code Apache-2.0; Vue is MIT (evidence:
  `docs/FRAMEWORK-CHOICE.md`).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`. Pairing
contract: `docs/PAIRING.md`.
