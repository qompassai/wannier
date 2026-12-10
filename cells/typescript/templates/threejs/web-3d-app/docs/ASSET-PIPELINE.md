# Asset pipeline — shrinking glTF before it ships

Models are built somewhere else and loaded here; the bytes are
decided before the loader ever runs. This section is the cell's
pipeline of record: inspect a model, compress it with
[gltf-transform](https://gltf-transform.dev/), and wire the loaders
the output requires. Commands verified against
`@gltf-transform/cli` 4.5.1 on 2026-12-09; loader behaviour verified
against the cell pin, three 0.187.0 (see the currency notes).

## Inspect first, then validate

Never guess where the bytes are. `inspect` prints the generator,
`extensionsUsed` / `extensionsRequired`, and one table each for
scenes, meshes, materials, textures and animations — a
geometry-heavy file and a texture-heavy file are obvious at a
glance, and the fix differs.

```bash
npx @gltf-transform/cli inspect model.glb
npx @gltf-transform/cli inspect model.glb --format csv
npx @gltf-transform/cli validate model.glb
```

`extensionsRequired` is the runtime contract: each entry maps to
loader wiring in the table below. `validate` runs the official
glTF validator and exits nonzero on errors, so it works as a CI
gate. Run `inspect` again after every pass and read which table
the savings came from.

## One pass: optimize

`optimize` chains the common passes (dedup, instance, palette,
flatten, join, weld, simplify, resample, prune, sparse), then
texture compression, then geometry compression last:

```bash
# Draco geometry + WebP textures, capped at 2048px
npx @gltf-transform/cli optimize model.glb model.opt.glb --compress draco --texture-compress webp --texture-size 2048
# GPU-resident textures instead of download size, keep every triangle
npx @gltf-transform/cli optimize model.glb model.opt.glb --texture-compress ktx2 --simplify false
```

Flags that matter (booleans take an explicit value):

- `--compress draco|meshopt|quantize` — geometry and animation
  compression. Default `meshopt`.
- `--texture-compress ktx2|webp|avif` — texture codec. Default
  `auto` (recompress in the original format).
- `--texture-size <px>` — texture dimension cap. Default 2048.
- `--simplify <bool>`, `--simplify-ratio <0-1>` (default 0),
  `--simplify-error <fraction>` (default 0.0001),
  `--simplify-lock-border <bool>` — simplification aims for the
  ratio while staying under the error bound.
- `--instance <bool>`, `--instance-min <count>` (default 5) —
  GPU instancing for repeated meshes.
- `--join <bool>` (requires `--flatten`), `--weld <bool>` —
  draw-call reduction and vertex merging; keep `--weld true` when
  simplifying, because `simplify` welds only unindexed primitives.
- `--meshopt-level medium|high` — default `high` in the CLI.

With `--texture-compress ktx2`, `optimize` picks bitstreams per
slot itself: UASTC for normal, occlusion and metallic-roughness,
ETC1S for the rest.

## Geometry compression — pick per model, not per project

- **Draco** (`draco` command) compresses triangle-mesh geometry
  only — not animation, morph targets, textures, points or lines.
  Runtime: DRACOLoader.
- **Meshopt** (`meshopt` command) compresses point, line and
  triangle geometry, morph targets and animation tracks, and
  decodes very quickly; pair it with lossless gzip or brotli over
  the wire. Runtime: MeshoptDecoder.
- **Quantize** (`quantize` command) stores float attributes as
  8- or 16-bit integers under KHR_mesh_quantization — smaller on
  disk and in GPU memory, and no decoder to wire; GLTFLoader
  reads quantized attributes natively.

```bash
npx @gltf-transform/cli draco model.glb model.opt.glb --method edgebreaker --quantize-position 14
npx @gltf-transform/cli meshopt model.glb model.opt.glb --level high
npx @gltf-transform/cli quantize model.glb model.opt.glb
npx @gltf-transform/cli gzip model.opt.glb
```

`gzip` writes `model.opt.glb.gz` beside its input; serve it with
`Content-Encoding: gzip` and the browser decompresses
transparently. It adds little on top of Draco or JPEG textures and
earns the most on top of meshopt and quantize.

**Compression runs last.** Every other command that rewrites the
model decodes Draco and meshopt geometry when it reads the file
(the CLI warns: "Decoded KHR_draco_mesh_compression. Further
compression will be lossy.") and writes it back uncompressed.
Make `draco`, `meshopt` or `optimize` the final step of a chain.

## Texture compression — two different problems

KTX2 (Basis Universal) stays compressed in GPU memory wherever
the GPU supports one of its transcode targets and uploads fast —
it optimises GPU memory and performance. WebP and AVIF shrink
the download and decompress to raw pixels in GPU memory, which
can occupy several times more there. Choose by which budget is
tight.

```bash
# KTX2: ETC1S for colour (smaller, lossier), UASTC for data maps (larger, cleaner)
npx @gltf-transform/cli etc1s model.glb model.opt.glb --quality 128
npx @gltf-transform/cli uastc model.glb model.opt.glb --level 4
# Download size: WebP or AVIF, quality 1-100
npx @gltf-transform/cli webp model.glb model.opt.glb --quality 80
# Cap dimensions of PNG or JPEG textures; never enlarges them
npx @gltf-transform/cli resize model.glb model.opt.glb --width 1024 --height 1024
```

KTX2 commands shell out to the `ktx` tool from KTX-Software
(4.4.0 or newer) — install it first. WebP and AVIF encode
in-process. The single `etc1s` / `uastc` commands convert every
texture to one bitstream; the per-slot split is what
`optimize --texture-compress ktx2` does for you, and `--slots`
selects texture roles by name for a custom split.

## Scene commands — when the problem is calls, not bytes

```bash
npx @gltf-transform/cli weld model.glb model.opt.glb
npx @gltf-transform/cli simplify model.glb model.opt.glb --ratio 0.5 --error 0.001
npx @gltf-transform/cli join model.glb model.opt.glb
npx @gltf-transform/cli instance model.glb model.opt.glb --min 5
npx @gltf-transform/cli dedup model.glb model.opt.glb
npx @gltf-transform/cli prune model.glb model.opt.glb
```

- `weld` merges bitwise-identical vertices and indexes the
  primitive. Run it before `simplify` and `meshopt`: meshopt's
  reorder step skips unindexed primitives.
- `simplify` removes triangles toward `--ratio` under the
  `--error` bound; `--lock-border true` preserves open edges.
  It is lossy — read the `inspect` diff.
- `join` merges compatible primitives to cut draw calls (it runs
  dedup and flatten itself first). In scenes that reuse one mesh
  heavily it inflates vertex count — use `instance` there.
- `instance` writes EXT_mesh_gpu_instancing for meshes referenced
  by several nodes; GLTFLoader renders those as an InstancedMesh
  with no runtime setup. It skips files containing animation, and
  instanced meshes must share materials.
- `dedup` merges redundant accessors, materials, meshes, skins
  and textures left by exporters.
- `prune` deletes properties no Scene references.

## Loader setup for each output

The pipeline choice decides the loader wiring — that is
`docs/snippets/asset-pipeline-loaders.ts`, gated against the pin.
The contract, per required extension:

| Extension | Wiring | Missing piece throws |
|---|---|---|
| KHR_draco_mesh_compression | `setDRACOLoader(new DRACOLoader())` | "No DRACOLoader instance provided" |
| EXT_meshopt_compression | `setMeshoptDecoder(MeshoptDecoder)` | "setMeshoptDecoder must be called before loading compressed files" |
| KHR_texture_basisu | `setKTX2Loader(ktx2Loader)` with `detectSupport(renderer)` run | "setKTX2Loader must be called…" / "Missing initialization with `.detectSupport( renderer )`" |
| KHR_mesh_quantization | none | — |
| EXT_mesh_gpu_instancing | none | — |
| EXT_texture_webp / EXT_texture_avif | none (browser decodes) | — |

## Scripted pipelines

When the CLI stops fitting — per-project defaults, CI, many
files — script the same transforms with the SDK
(`@gltf-transform/core`, `/extensions`, `/functions`): build a
`NodeIO`, register **every** extension (the I/O writes only
registered extensions; an unregistered one is dropped on read or
throws if required), register codec dependencies
(`draco3d.decoder` / `draco3d.encoder` from `draco3dgltf`;
`meshopt.encoder` after `await MeshoptEncoder.ready`), transform,
and write. Compression still runs at write time, so it stays the
last step.

## Currency notes — checked against the pin (three 0.187.0)

This material descends from guidance written against r186; every
claim below was re-checked against the r187 sources on
2026-12-09, and the pack follows r187 where they differ:

- **Decoder defaults hold.** DRACOLoader's default decoder paths
  and KTX2Loader's default transcoder path resolve relative to
  the three package itself (`import.meta.url`), so the
  package-default wiring in the snippet is correct at r187 —
  older-era guidance that sets a CDN decoder path by default is
  stale. `setDecoderPath` also accepts a `{ js, wasm }` object
  at r187.
- **`DRACOLoader.setDecoderConfig` is deprecated** (the r187
  source warns it will be removed in r194). Do not call it; the
  WASM decoder is used wherever WebAssembly exists.
- **`KTX2Loader.detectSupportAsync` is deprecated since r181.**
  Call `detectSupport(renderer)`; under WebGPURenderer, await
  `renderer.init()` first, because detectSupport reads the
  renderer's backend.
- **React output is out of this cell.** The source material's
  gltfjsx section targets React Three Fiber; this cell is a
  vanilla TypeScript cell and carries no React surface. That
  material is not adapted here — it belongs, if anywhere, to a
  future react framework cell.

## Provenance

Adapted 2026-12-09 from CloudAI-X's `threejs-asset-pipeline`
skill (MIT License, Copyright (c) 2026 CloudAI-X —
https://github.com/CloudAI-X/threejs-skills), re-derived against
three 0.187.0 as recorded above; no source text is reproduced.
Attribution of record: `docs/LINKS.md`.
