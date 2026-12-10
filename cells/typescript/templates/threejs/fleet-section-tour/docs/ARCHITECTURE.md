# Architecture — the rendered project

The rendered project is a chaptered section tour: one progress value
drives four vignettes on a single continuous-feeling camera path,
and every visual state — camera, actors, ribbon, scan inversion,
fade overlay, DOM annotation layer — is a pure function of that
value.

```mermaid
flowchart TD
    HTML[index.html<br/>#app · #typecol · #chrome · #hotspots · #callout · #fade] --> MAIN[src/main.ts<br/>entry: main → createTour]
    MATH[src/tour-math.ts<br/>clamp · smoothstep · easeInOutCubic<br/>chapterIndexAt · chapterLocalAt] --> MAIN
    MAIN --> DRIVERS[Progress drivers<br/>autoplay 24 s · wheel scrub<br/>prev/next + pills tween · ?render __setProgress]
    DRIVERS --> APPLY[applyState p<br/>the single state path]
    APPLY --> CAM[Camera keys<br/>per-chapter pos+target, smoothstep]
    APPLY --> CH1[Ch 1 medallion<br/>needle sweep · hotspot anchors]
    APPLY --> CH2[Ch 2 harbour<br/>token on route · intent ribbon]
    APPLY --> CH3[Ch 3 census<br/>scan twin Points · ghost token · cyan ribbon]
    APPLY --> CH4[Ch 4 gate<br/>document · descending seal · ribbon detour]
    APPLY --> DOM[DOM layer<br/>type column swap · pill highlight<br/>hotspot projection · callout · fade overlay]
    APPLY --> READY[first frame rendered<br/>dataset.threeReady = true]
    VITE[vite.config.ts<br/>Vite 8 build] --> DIST[dist/<br/>static, no CDN]
    MAIN --> VITE
```

```mermaid
sequenceDiagram
    participant Driver as Progress driver
    participant Main as src/main.ts applyState(p)
    participant GL as WebGLRenderer
    Driver->>Main: p in [0, 1]
    Main->>Main: chapter = chapterIndexAt(p), local = chapterLocalAt(p)
    Main->>Main: scan amount from boundary ramps
    Main->>Main: camera lerp · chapter actors · ribbon slices
    Main->>Main: DOM: copy swap on chapter change, hotspots projected
    Main->>GL: render(scene, camera)
    GL-->>Main: first frame only: dataset.threeReady = "true"
```

## Notes

- **Module structure:** `src/main.ts` owns the scene lifecycle and
  the tour; `src/tour-math.ts` holds the pure progress helpers (no
  DOM, no three.js) so the progress model is testable in isolation.
  Diagram nodes map to payload paths one-to-one: `index.html` →
  `template/index.html.jinja`, `src/main.ts` →
  `template/src/main.ts`, `src/tour-math.ts` →
  `template/src/tour-math.ts`, the build node →
  `template/vite.config.ts`.
- **One state path:** autoplay, wheel scrubbing, chapter tweens,
  and the deterministic `?render` hook (`window.__setProgress`) all
  call the same `applyState(p)`. There is no wall-clock-driven scene
  state anywhere; scrubbing backwards reproduces earlier frames
  exactly (the ribbon rebuild rule keys on the revealed slice's
  point count, so a scrub back unreveals it).
- **Chapter grammar:** four equal quarters. Between chapters the
  camera keyframes jump; a fade-through-background overlay (opacity
  a function of distance to the boundary) covers the cut, and the
  final 3% of progress fades to the background so the sequence loops
  onto its first frame.
- **Scan inversion:** the census chapter reuses the harbour group
  through a pre-built Points twin (`buildScanTwin`) — same geometry,
  same transforms, white point material; the swap is a background /
  fog colour lerp plus a visibility toggle at the ramp midpoint.
- **Ownership:** the renderer, the `resize` / `wheel` listeners, and
  the animation loop each have exactly one owner; `pagehide`
  triggers the single dispose path, which also disposes the three
  ribbons' rebuilt tube geometries.
- **Failure surface:** startup failures are DOM-visible (`#error`,
  `role="alert"`) and machine-visible (`dataset.threeError`); page
  content never depends on `innerHTML` for error text.
