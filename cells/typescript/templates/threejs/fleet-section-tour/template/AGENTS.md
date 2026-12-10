# AGENTS.md

Agent configuration for this project (rendered from the wannier
`fleet-section-tour` Three.js cell).

- **Stack:** TypeScript (strict profile) + Three.js + Vite. Exact
  versions are pinned in `package.json`; `package-lock.json` is the
  install of record — install with `npm ci`, never a floating install.
- **No CDN, ever.** Every import resolves from `node_modules` via the
  lockfile. The built `dist/` is self-contained and servable as static
  files. Do not add remote module URLs, import maps pointing at CDNs,
  or runtime fetches of libraries.
- **Tour contract:** scene state is a pure function of one progress
  value `p ∈ [0, 1]` (four chapters, equal quarters). All animation —
  camera, token, ribbon, seal — is derived from `p` in
  `src/main.ts`; pure helpers live in `src/tour-math.ts`. Never add
  wall-clock-driven scene state: autoplay, wheel scrubbing, chapter
  jumps, and the `?render` hook (`window.__setProgress`) all drive the
  same `applyState(p)` path.
- **Gates before claiming done:** `npm ci`, `npm run typecheck`,
  `npm run lint`, `npm run build` — all green. The ready contract:
  after the first rendered frame, the page sets
  `document.documentElement.dataset.threeReady = "true"`; startup
  failures surface in the `#error` element and set
  `dataset.threeError`.
- **Style:** Tiger Style TypeScript — strict null handling, named
  bounds for every loop/delta/pixel ratio, explicit types on exported
  functions, one owner per resource (renderer, listeners, animation
  loop) with disposal on teardown. Errors are shown with
  `textContent`, never `innerHTML`.
- **Dev environment:** `flake.nix` (Node.js 22) or any Node >= 22.
