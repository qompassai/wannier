# fleet-section-tour — TypeScript × Three.js section-tour template

A wannier cell that renders a chaptered, scroll-scrubbed Three.js
section tour: four vignettes on one continuous-feeling eased camera
path, scene state a pure function of a single progress value, a
fixed type column and bottom chrome over a full-bleed scene, an
intent ribbon as the signature element, a mid-tour scan-mode
material inversion, and a hotspot + callout annotation layer. The
payload's story is an original Qompass fleet tour — The Medallion,
The Harbour, The Census, The Gate — told with a clay diorama kit,
one saturated accent, and one warning accent used exactly once.

- **Taxonomy:** language `typescript` · framework `threejs` ·
  use-case `fleet-section-tour` (PLAN vocabulary: `site`-class,
  chaptered narrative surface).
- **Render address:**
  `wannier copy <wannier-repo>//cells/typescript/templates/threejs/fleet-section-tour <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (npm registry, checked 2026-12-10):** `three` 0.187.0,
  `@types/three` 0.187.0, `vite` 8.4.2, `typescript` 7.0.2,
  `@biomejs/biome` 2.6.10. Node >= 22.

## Decision tree — is a section tour the right tool here?

Work the branches in order; each condition is checkable before you
write code.

1. **The deliverable is a complete game** — levels, physics, audio,
   input maps, save state, an editor — not a narrative surface
   inside a page. Check: list the systems you need; if most are
   game-engine systems, this is engine work. → **Engine-class tools**
   (Unity, Unreal, Godot) with their web export; do not rebuild an
   engine on a rendering library.
2. **The deliverable is a static product viewer or a simple scene**
   — one object or one space, orbit controls, no chapters, no
   annotation layer, no story to scrub through. Check: if a single
   scene with a caption covers the brief, the tour machinery is
   weight you do not need. → **The `web-3d-app` cell**
   (`cells/typescript/templates/threejs/web-3d-app`).
3. **The deliverable is a chaptered, scroll-scrubbed or auto-played
   section tour** — distinct vignettes on one eased camera path, a
   persistent type column and chrome over the scene, hotspots with
   callout cards annotating the geometry, and a sequence that can
   loop. Check: name the chapters and what the reader learns in
   each; if you cannot, it is branch 2. → **Three.js — this cell.**
4. **The team and codebase are Rust-first** and the surface must
   share types with a Rust backend, accepting a multi-megabyte Wasm
   payload and a smaller web ecosystem. Check: measure the Wasm
   budget the page can afford; if Rust sharing is not a hard
   requirement, it does not pay for itself. → **wgpu / Wasm**
   (Rust compiled to WebAssembly).
5. **You want a batteries-included web 3D framework** — built-in
   physics, GUI, particles, and an inspector — and accept a larger
   bundle and a more opinionated API than a rendering library.
   Check: weigh the bundle budget and whether you will actually use
   the built-ins in the first milestone. → **Babylon.js.**

**Recommendation:** for a chaptered narrative surface on the web —
a product story, a fleet or facility tour, an annotated walkthrough
that must autoplay, scrub, and loop — Three.js via this cell is the
default. Drop to branch 2 the moment the chapters disappear, and
escalate to branches 1, 4, or 5 only when their checkable condition
is actually met.

## Gates (evidence of record, 2026-12-10)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; `wannier verify` on a render exits 0.
2. In the render: `npm ci` from the committed lockfile,
   `npm run typecheck`, `npm run lint`, `npm run build` — all green.
3. Headless smoke: the built `dist/` served locally and loaded in
   headless Chromium (SwiftShader WebGL); the canvas exists,
   `data-three-ready="true"` is set after the first frame, and no
   page errors occur.
4. Snippet gate: every `docs/snippets/` file typechecks against the
   pin with the rendered project's toolchain.

## Publish cues

Dry-run only (wannier never publishes): `npm publish --dry-run`
(the rendered package is `private` until a publisher removes it).

## Docs pack

- `docs/ARCHITECTURE.md` — progress model, chapter grammar, and
  render loop (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` — gated code fragments: the
  progress driver, the ribbon reveal, the scan swap, and hotspot
  projection.
- `docs/LINKS.md` — official links with dated currency evidence.
- Framework entry: `cells/typescript/template/frameworks/threejs/README.md`.
