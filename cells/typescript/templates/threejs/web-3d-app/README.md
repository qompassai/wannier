# web-3d-app — TypeScript × Three.js framework template

A wannier cell that renders a self-contained Three.js 3D web
application: strict TypeScript, Vite, exact version pins, a committed
lockfile, and a real first scene (renderer, perspective camera, lit
and shadow-casting geometry, animation loop, resize handling). The
estate's 3D web work is self-contained pages with no runtime CDN;
this cell is that shape with a build step — every import resolves
from `node_modules` via the lockfile and the built `dist/` is
static.

- **Taxonomy:** language `typescript` · framework `threejs` ·
  use-case `web-3d-app` (PLAN vocabulary: `site`-class, interactive
  3D surface).
- **Render address:**
  `wannier copy <wannier-repo>//cells/typescript/templates/threejs/web-3d-app <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (npm registry, checked 2026-12-09):** `three` 0.187.0,
  `@types/three` 0.187.0, `vite` 8.4.2, `typescript` 7.0.2,
  `@biomejs/biome` 2.6.10. Node >= 22.

## Decision tree — is Three.js the right tool here?

Work the branches in order; each condition is checkable before you
write code.

1. **The deliverable is a complete game** — levels, physics, audio,
   input maps, save state, an editor — not a 3D surface inside a
   page. Check: list the systems you need; if most are game-engine
   systems, this is engine work. → **Engine-class tools** (Unity,
   Unreal, Godot) with their web export; do not rebuild an engine
   on a rendering library.
2. **The team and codebase are Rust-first** and the 3D surface must
   share types with a Rust backend, accepting a multi-megabyte Wasm
   payload and a smaller web ecosystem. Check: measure the Wasm
   budget the page can afford; if Rust sharing is not a hard
   requirement, it does not pay for itself. → **wgpu / Wasm**
   (Rust compiled to WebAssembly).
3. **You need compute shaders or WebGPU-only features** and accept
   hand-writing WGSL, pipeline state, and buffer management with no
   scene graph. Check: name the exact WebGPU feature you need; if
   it is "performance" in the abstract, you do not need this yet.
   → **Raw WebGPU.**
4. **You want an batteries-included web 3D framework** — built-in
   physics, GUI, particles, and an inspector — and accept a larger
   bundle and a more opinionated API than a rendering library.
   Check: weigh the bundle budget and whether you will actually use
   the built-ins in the first milestone. → **Babylon.js.**
5. **You need a 3D scene embedded in a web page or app** — product
   viewers, data visualisation, interactive diagrams, portfolio and
   analysis surfaces — with full control over the render loop and a
   small, tree-shakeable dependency. Check: the scene is content
   inside a page, the page owns the UI, and DOM accessibility must
   stay real. → **Three.js — this cell.**

**Recommendation:** for the estate's 3D web work (self-contained
pages, DOM-first UI, 3D as a surface inside the page), Three.js via
this cell is the default. Escalate to branches 1–4 only when their
checkable condition is actually met.

If the branch lands here and the project ships real models, work
`docs/ASSET-PIPELINE.md` before writing loaders — model bytes are
decided there — and `docs/PERFORMANCE.md` when a scene runs slow.

## Gates (evidence of record, 2026-12-09)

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

- `docs/ARCHITECTURE.md` — module structure and render loop (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` — gated code fragments.
- `docs/ASSET-PIPELINE.md` — gltf-transform pipeline: inspect,
  compress, and the loader wiring each output requires.
- `docs/PERFORMANCE.md` — measurement discipline and the
  draw-call / fill-rate / memory levers it justifies.
- `docs/LINKS.md` — official links with dated currency evidence.
- Framework entry: `cells/typescript/template/frameworks/threejs/README.md`.
