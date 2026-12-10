# Performance — measure first, then cut what the numbers name

Optimise what the numbers name, not what a hunch suspects. This
section is the cell's measurement discipline and the levers it
justifies, verified against the cell pin, three 0.187.0 (see the
currency notes). The gated fragments are
`docs/snippets/performance-info.ts` (reading the counters) and
`docs/snippets/instancing.ts` (the commonest draw-call cut).

## Reading renderer.info

`renderer.info` is read **after** `render()`. While
`info.autoReset` is on (the default) the counters reset at the
start of every `render()` call, so they describe the render just
drawn — shadow-map passes included: each shadow-casting light
re-draws its casters inside the same `render()`, and those draws
appear in `calls` and `triangles`. Reading before `render()`
reports the previous frame, and a frame with several `render()`
calls (picking, reflections, post passes) shows only the last
one's numbers unless you set `info.autoReset = false` and call
`info.reset()` yourself once per frame, after the last render.

- `info.render.calls` / `.triangles` / `.lines` / `.points` —
  work submitted by the render.
- `info.memory.geometries` / `.textures` — GPU uploads currently
  alive. They count uploads, **not bytes**, and drop when the
  matching `dispose()` runs. Geometries and textures upload once
  and are shared by every mesh that references them.
- `info.programs` — compiled shader programs in the cache.

Frame time: average the `THREE.Timer` interval over a window of
frames (the sampler snippet uses 60) — single frames jitter too
much to compare, and the interval never drops below one display
refresh, so it shows dropped frames, not headroom. Time the CPU
side separately with `performance.now()` around the work: the GPU
executes the submitted commands later. For anything deeper, the
browser's performance profiler is the tool; `renderer.info`
tells you where to point it.

## Draw calls

Each visible mesh queues one draw call — one per geometry group
when the material is an array. Two multipliers: a `transparent`
material with `side: THREE.DoubleSide` draws each mesh twice
(back faces, then front faces) unless `forceSinglePass: true`
makes it one; and while any MeshPhysicalMaterial with
`transmission` above 0 is in view, every opaque object is drawn a
second time into the transmission buffer. Without those, a
thousand single-material meshes is a thousand draw calls, and
`info.render.calls` is the number to watch. The reducers, in the
order to reach for them:

1. **Merge static geometry.** Meshes that never move and share
   one material become one mesh and one call
   (`BufferGeometryUtils.mergeGeometries`; inputs need matching
   attributes and index state). The trade: the merged mesh has a
   single bounding sphere, so frustum culling is all-or-nothing.
   Merge per world-sized cluster, not one merge per level.
2. **Instance repeats.** One geometry, many transforms, one
   call — `docs/snippets/instancing.ts`. Culling tests one sphere
   around all instances; after moving instances, set
   `instanceMatrix.needsUpdate` and call
   `computeBoundingSphere()` again.
3. **Batch different geometries.** `BatchedMesh` packs many
   geometries sharing one material into shared buffers and,
   unlike InstancedMesh, culls and sorts **each instance** on its
   own (`perObjectFrustumCulled` and `sortObjects`, both on by
   default). A geometry renders only through an instance:
   `addGeometry` first, then `addInstance` per placement.
4. **Drop detail with distance.** `THREE.LOD` keeps every level
   as a child and shows only the level for the current camera
   distance — triangle count falls with distance; the call count
   stays the same.

And let culling work: frustum culling is on by default and a
failed bounding-sphere test removes the draw entirely. Two ways
to lose it silently — editing vertices on the CPU without
`geometry.computeBoundingSphere()` leaves a stale sphere (one
left smaller than the moved vertices hides the mesh while it is
still in view), and moving vertices in a shader leaves the CPU
sphere untouched, so set `frustumCulled = false` on **that one
mesh**, never scene-wide.

## GPU memory

`info.memory.textures` counts textures; the byte math is yours.
An RGBA8 texture costs 4 bytes per pixel plus a third again for
the default mip chain — a 2048×2048 colour map is roughly
22 MB of VRAM. Three levers:

- **Compressed KTX2** stays compressed in VRAM (transcoded to
  the block format the GPU supports; KTX2Loader falls back to
  uncompressed RGBA when none fits) — see
  `docs/ASSET-PIPELINE.md`. A PNG or JPEG expands to 4 bytes per
  pixel.
- **Size.** A 1024 texture is a quarter of a 2048 one. Author
  colour maps at the size they appear on screen and let
  mipmapping handle distance.
- **Disposal.** `geometry.dispose()` frees its GPU buffers at
  once; `texture.dispose()` frees the GPU texture once no other
  undisposed texture shares it. `material.dispose()` releases
  shader programs — **never its textures**: walk the material's
  values and dispose each texture separately, or
  `info.memory.textures` does not drop. Nothing counts meshes,
  and a mesh that still uses a disposed geometry or texture
  uploads it again on its next render, so dispose only what
  nothing still renders. To free a whole subtree, traverse it —
  `Object3D.dispose()` frees renderer state for that one object
  and does not visit children.

## Fill rate

Fill rate is fragment work: pixels shaded per frame. The drawing
buffer is `width × ratio` by `height × ratio`, so shading cost
scales with the pixel ratio **squared** — a 3× display shades
9× the pixels of 1×. Cap it:
`renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2))`.

Overdraw: opaque draws first, then transmissive, then
transparent back-to-front. Stacked transparent layers cannot
reject each other — every layer behind another transparent
surface still shades its pixels, and a full-screen transparent
overlay shades every pixel once more on top of the scene. Prefer
opaque materials where the look allows, and keep transparent
quads few and small. `renderer.info` will not show overdraw —
calls and triangles stay identical; only frame time moves.

Shadow maps: each shadow-casting light renders its casters into
a depth texture every frame while shadow updates are on, and
those draws appear in `info.render.calls` (a PointLight up to
six times per caster, once per cube face; with VSMShadowMap the
receivers too, plus two blur draws). Defaults are small
(512×512); raise knowingly, tighten the shadow camera bounds to
cut the casters drawn, and freeze static scenery:

```ts
renderer.shadowMap.autoUpdate = false;
renderer.shadowMap.needsUpdate = true; // draw the maps once more, then freeze
```

## CPU work in the loop

- **Static transforms.** Every `render()` calls
  `scene.updateMatrixWorld()`, recomposing each object's matrix
  while `matrixAutoUpdate` is on (the default). For scenery that
  never moves: `mesh.matrixAutoUpdate = false; mesh.updateMatrix()`
  once — and from then on, every move is manual
  (`position.set(...)` then `updateMatrix()`), because the
  renderer no longer recomposes it.
- **Raycasting.** `intersectObjects(objects, true)` walks every
  descendant and tests each one (layers test, bounding sphere,
  then triangles), and a pointermove handler runs it on every
  event. Narrow the input instead of filtering the output:
  enable pickable meshes on a dedicated layer, `raycaster.layers.set(1)`,
  and intersect an explicit list with recursion off — the
  pattern is `docs/snippets/raycast-pointer.ts` plus the layer
  discipline here.
- **No allocations in the loop.** Per-frame objects become
  garbage, and collection pauses show up as periodic frame
  spikes. Declare vectors and matrices once, outside the loop,
  and reuse them.

## Shader compile stalls

Programs build lazily: the first frame a material renders under
conditions it has not seen — a different light count, fog
switched on for it — stalls while its shader compiles. Build
them during loading instead: `await renderer.compileAsync(scene, camera)`
uses KHR_parallel_shader_compile where available and resolves
only when every program is complete; `renderer.compile()` issues
the same builds but returns at once, so the first render still
waits for unfinished programs. Prefer the async form. Settings
compiled into the shader (`transparent`, `side`, `blending`,
`flatShading`, `vertexColors`, and the rest) build a new program
when flipped and need `material.needsUpdate = true` — avoid
flipping them at runtime.

## Currency notes — checked against the pin (three 0.187.0)

This material descends from guidance written against r186;
every claim below was re-checked against the r187 sources on
2026-12-09, and the pack follows r187 where they differ:

- **`THREE.Clock` is deprecated at r187** — the type declarations
  direct you to `THREE.Timer`, which is what the sampler snippet
  uses (`timer.update()`, then `getDelta()` / `getElapsed()` may
  be called repeatedly per step without consuming the delta —
  with Clock, `getElapsedTime()` consumed it). Timer also
  `connect(document)`s so it pauses while the tab is hidden.
- **`PCFSoftShadowMap` is removed at r187**, not merely
  deprecated: the shadow map warns "PCFSoftShadowMap has been
  removed. Using PCFShadowMap instead." and falls back. Use
  `THREE.PCFShadowMap` (or VSM / Basic) directly.
- **`renderer.setAnimationLoop` is the loop of record** — a
  WebXR session runs only the callback given to it, and raw
  `requestAnimationFrame` loops are not used in this cell
  (`docs/snippets/animation-loop.ts`).
- **WebGPU is out of this cell's payload.** The source
  material's WebGPURenderer counters (`info.render.drawCalls`,
  `info.memory.total`) and TSL compute patterns are real at
  r187 but belong to a WebGPU surface, which this WebGL cell is
  not; they are not adapted here. The one WebGPU fact the pack
  keeps is in `docs/ASSET-PIPELINE.md`: KTX2 `detectSupport`
  ordering after `renderer.init()`.

## Provenance

Adapted 2026-12-09 from CloudAI-X's `threejs-performance`
skill (MIT License, Copyright (c) 2026 CloudAI-X —
https://github.com/CloudAI-X/threejs-skills), re-derived against
three 0.187.0 as recorded above; no source text is reproduced.
Attribution of record: `docs/LINKS.md`.
