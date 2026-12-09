# Architecture — the rendered project

The rendered project is deliberately small: one entry module owns
the whole scene lifecycle, and Vite turns it into a static,
self-contained `dist/`.

```mermaid
flowchart TD
    HTML[index.html<br/>#app · #status · #error] --> MAIN[src/main.ts<br/>entry: main]
    MAIN --> GUARD[requireElement<br/>DOM boundary guards]
    MAIN --> CREATE[createScene<br/>renderer · scene · camera]
    CREATE --> LIGHTS[AmbientLight + DirectionalLight<br/>shadow-casting key light]
    CREATE --> MESHES[Ground plane · Box · TorusKnot<br/>castShadow / receiveShadow]
    CREATE --> LOOP[setAnimationLoop<br/>Clock delta clamped to 0.05 s]
    LOOP --> READY[first frame rendered<br/>dataset.threeReady = true]
    MAIN --> ERR[showError<br/>#error textContent · dataset.threeError]
    MAIN --> DISPOSE[pagehide → dispose<br/>loop · listeners · geometries · renderer]
    VITE[vite.config.ts<br/>Vite 8 build] --> DIST[dist/<br/>static, no CDN]
    MAIN --> VITE
```

```mermaid
sequenceDiagram
    participant Page as index.html
    participant Main as src/main.ts
    participant GL as WebGLRenderer
    Page->>Main: module loads
    Main->>Main: requireElement(#app, #status, #error)
    alt element missing or WebGL unavailable
        Main->>Page: #error text + dataset.threeError
    else scene created
        Main->>GL: setAnimationLoop(tick)
        GL->>GL: render(scene, camera)
        GL-->>Page: dataset.threeReady = "true" (first frame only)
        loop each frame
            GL->>GL: clamped delta → rotate meshes → render
        end
        Page->>Main: pagehide
        Main->>GL: dispose all owned resources
    end
```

## Notes

- **Module structure:** `src/main.ts` is the only application module
  at render time; it separates the pure contract (named bounds at
  the top of the file) from the effectful adapters (`createScene`,
  `showError`). Diagram nodes map to payload paths one-to-one:
  `index.html` → `template/index.html.jinja`, `src/main.ts` →
  `template/src/main.ts`, the build node → `template/vite.config.ts`.
- **Ownership:** the renderer, the `resize` listener, and the
  animation loop each have exactly one owner (`createScene`'s
  returned handles); `pagehide` triggers the single dispose path.
- **Render loop discipline:** the frame delta is clamped
  (`DELTA_SECONDS_MAX = 0.05`), so a backgrounded tab cannot produce
  a physics/teleport jump on return. The ready marker is set inside
  the loop, after `renderer.render` returns for the first frame —
  never at setup time.
- **Failure surface:** startup failures are DOM-visible (`#error`,
  `role="alert"`) and machine-visible (`dataset.threeError`); page
  content never depends on `innerHTML` for error text.
