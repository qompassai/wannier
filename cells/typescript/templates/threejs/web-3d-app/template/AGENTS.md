# AGENTS.md

Agent configuration for this project (rendered from the wannier
`web-3d-app` Three.js cell).

- **Stack:** TypeScript (strict profile) + Three.js + Vite. Exact
  versions are pinned in `package.json`; `package-lock.json` is the
  install of record — install with `npm ci`, never a floating install.
- **No CDN, ever.** Every import resolves from `node_modules` via the
  lockfile. The built `dist/` is self-contained and servable as static
  files. Do not add remote module URLs, import maps pointing at CDNs,
  or runtime fetches of libraries.
- **Gates before claiming done:** `npm ci`, `npm run typecheck`,
  `npm run lint`, `npm run build` — all green. The hello-surface
  contract: after the first rendered frame, the page sets
  `document.documentElement.dataset.threeReady = "true"`; startup
  failures surface in the `#error` element and set
  `dataset.threeError`.
- **Style:** Tiger Style TypeScript — strict null handling, named
  bounds for every loop/delta/pixel ratio, explicit types on exported
  functions, one owner per resource (renderer, listeners, animation
  loop) with disposal on teardown. Errors are shown with
  `textContent`, never `innerHTML`.
- **Dev environment:** `flake.nix` (Node.js 22) or any Node >= 22.
