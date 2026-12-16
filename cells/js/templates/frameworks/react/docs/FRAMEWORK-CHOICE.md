# Framework choice — React for the SPA frontend

Why this cell is React, and the evidence for its pins.

- **Version + licence (verified 2026-12-15).** `react` 19.3.1 is the
  current release on the npm registry (`npm view react version` →
  `19.3.1`; `npm view react license` → `MIT`). The upstream
  licence was re-checked directly: the `LICENSE` file in
  `facebook/react` opens "MIT License / Copyright (c) Meta
  Platforms, Inc. and affiliates." — MIT, no duties beyond the
  licence notice. `react-dom` is pinned at the same 19.3.1.
- **Build/serve shape.** Vite 8.4.4 (`npm view vite version`) is the
  build tool: `vite` for dev (with the `/api` proxy — see
  PAIRING.md), `vite build` emits a static `dist/` (hashed assets +
  `index.html`) that any static host or the Python tier serves.
  `@vitejs/plugin-react` 6.3.1 (`npm view @vitejs/plugin-react
  version`) is the React plugin; its peer range is `vite: ^8.0.0`,
  satisfied exactly by the 8.4.4 pin.
- **TypeScript pin.** `typescript` 7.0.2 — the newest release on
  the registry and the coordinator pin; no peer constraint in the
  toolchain rejects it (plugin-react's peers name vite, not
  typescript; vitest 5.1.2 accepts the vite 8 line). `tsconfig.json`
  follows the estate posture: `strict`,
  `noUncheckedIndexedAccess`, `noImplicitOverride`,
  `module: "ESNext"`, `moduleResolution: "bundler"` (the variant
  Vite mandates — no deviation).
- **Test + lint pins.** `vitest` 5.1.2, `@testing-library/react`
  16.3.3 with `@testing-library/dom` 10.4.2 (its peer, pinned
  explicitly), `jsdom` 31.3.0 as the test environment,
  `@biomejs/biome` 2.6.11 for the one `biome check .` lint/format
  gate. Types: `@types/react` 19.3.4, `@types/react-dom` 19.3.0.
- **LSP of record.** ts_ls (typescript-language-server), per the
  estate JS standard; Biome's language server backs lint/format.
- **Deviations.** None from the CELL-SPEC standard.
- **Not this cell:** SSR/SEO-first sites (Next cell), a Vue or
  Svelte team's SPA (their cells), server-rendered pages with local
  interactivity only (htmx/Alpine cells).
