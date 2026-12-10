# AGENTS.md

Agent configuration for this project (rendered from the wannier
`programmatic-video` Remotion cell).

- **Stack:** TypeScript (strict profile) + React 19 + Remotion
  4.0.549. Exact versions are pinned in `package.json`;
  `package-lock.json` is the install of record — install with
  `npm ci`, never a floating install.
- **Lockstep law:** every `remotion` / `@remotion/*` package
  carries the SAME version, with no `^` ranges. Mixed versions
  throw at runtime. Audit with `npm run versions`
  (`npx remotion versions`); add packages with
  `npx remotion add <pkg>` so the version matches.
- **Determinism is the contract.** A composition is a pure
  function of the frame number:
  - No `Math.random()` — use `random(seed)` from `remotion`
    (same seed → same value, every thread, every machine).
  - No wall clock (`Date.now`, `performance.now`), no CSS
    animations/transitions, no `setTimeout`-driven motion.
    The frame from `useCurrentFrame()` is the only clock.
  - Async work goes through `useDelayRender()` /
    `calculateMetadata()` — never render a frame half-loaded.
  - Assets live in `public/` and are referenced with
    `staticFile()`; use `<Img>`, `<Video>` and `<Audio>`
    (the media components), never the native tags, so assets
    are fully loaded and timeline-synced before capture.
  - **No remote assets, no CDN, ever.** A render must be
    reproducible from the repo alone.
- **Render settings of record** live in `remotion.config.ts`
  (PNG frame capture, yuv420p, h264) — do not override them
  with ad-hoc CLI flags.
- **Gates before claiming done:** `npm ci`,
  `npm run typecheck`, `npm run lint`, `npm run build`, and a
  real render (`npm run render`) whose output plays. A
  composition that only previews in Studio is not proven.
- **Framework licence:** Remotion itself is under the
  Remotion License (free for individuals and organisations
  with up to 3 people, commercial use included; a Company
  License is required above that). This project's own code
  is under the licence in `LICENSE` — the two are separate
  instruments; do not conflate them. See the cell's
  `docs/LINKS.md`.
- **Style:** Tiger Style TypeScript — strict null handling,
  named constants for every timing/geometry value (see
  `TITLE_CARD` in `src/TitleCard.tsx`), explicit types on
  exported functions.
- **Dev environment:** `flake.nix` (Node.js 22) or any
  Node >= 22.
