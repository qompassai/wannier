# Three.js — TypeScript

- **Verdict:** CURRENT (2026-12-09)
- **What it is:** A JavaScript/TypeScript 3D rendering library
  (scene graph, cameras, materials, lights, loaders) that renders
  to WebGL — and, in recent releases, WebGPU — inside a web page.
  It is a library, not a game engine: the page owns the UI, the
  loop, and the application structure.
- **Use-case fit:** The right tool for 3D surfaces embedded in web
  pages and apps — product viewers, data visualisation, interactive
  diagrams, analysis and portfolio surfaces — especially where the
  deliverable must be self-contained static files with no runtime
  CDN. Not the right tool for a complete game (use an engine-class
  tool), for Rust-first stacks that must share types with a backend
  (consider wgpu/Wasm), or for raw compute-shader work (use raw
  WebGPU directly).
- **Wannier cell:** `cells/typescript/templates/threejs/web-3d-app`
  in qompassai/wannier — strict TypeScript + Vite, exact pins,
  committed lockfile, gated snippets and a headless ready-marker
  smoke.
- **Section-tour cell:** `cells/typescript/templates/threejs/fleet-section-tour`
  in qompassai/wannier — the chaptered, scroll-scrubbed variant:
  four vignettes on one eased camera path, scene state a pure
  function of progress, intent ribbon, scan-mode inversion, and a
  hotspot/callout annotation layer, on the same pins and gates.
- **STACK-FIT:** no cell in STACK-FIT (the frameworks-research set
  carried no three.js file; this entry is the fresh record).

## Maintenance evidence (checked 2026-12-09)

- Latest release: r187 (`three` 0.187.0), 2026-10-30 —
  https://github.com/mrdoob/three.js/releases and the npm registry
  (`npm view three version`, queried 2026-12-09) agree. Passes the
  12-month release-recency check.
- Default-branch activity: commits on 2026-12-09
  (`9bf6d406a1`, 2026-12-09T16:14:15Z) —
  https://github.com/mrdoob/three.js/commits/dev — passes the
  6-month activity check.
- Death flags: none found — repository not archived, no deprecated /
  EOL / unmaintained notice in the repo or docs (2026-12-09).
- Governance: Ricardo Cabello (mrdoob) and an active maintainer /
  contributor community —
  https://github.com/mrdoob/three.js/graphs/contributors

## Links

- Official documentation: https://threejs.org/docs/
- Reference / API: https://threejs.org/docs/#api/en/core/Scene
- Repository: https://github.com/mrdoob/three.js
- Changelog / releases: https://github.com/mrdoob/three.js/releases
- Community / support: https://discourse.threejs.org/
