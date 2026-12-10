# Snippets

Idiomatic fragments for this template, pinned to the same versions as
the payload (`three` 0.187.0, `@types/three` 0.187.0, TypeScript
7.0.2). Each snippet below is a file under `docs/snippets/` with
identical contents, and every file typechecks against the pin with
the rendered project's toolchain (`tsc --noEmit`) — that is the
snippet gate.

These are the four mechanisms the tour itself is built from; the
payload's `src/main.ts` is their composition.

## Progress driver — one value drives the whole tour

The pattern the whole template hangs on: chapter lookup, the scan ramp, and the fade overlay as pure functions of progress.

File: `docs/snippets/progress-driver.ts`

```ts
const CHAPTER_COUNT = 4;
const BOUNDARY_FADE_WIDTH = 0.03;
const LOOP_FADE_START = 0.97;

export interface TourProgress {
  /** Chapter index in 0..CHAPTER_COUNT-1. */
  readonly chapter: number;
  /** Progress within the chapter, in [0, 1]. */
  readonly local: number;
  /** Scan-mode amount: 0 in clay chapters, 1 in the census chapter. */
  readonly scanAmount: number;
  /** Fade-through-background overlay opacity, in [0, 1]. */
  readonly fadeOpacity: number;
}

function clamp01(value: number): number {
  return Math.min(1, Math.max(0, value));
}

function smoothstep(edge0: number, edge1: number, x: number): number {
  const t = clamp01((x - edge0) / (edge1 - edge0));
  return t * t * (3 - 2 * t);
}

/**
 * Progress driver: the whole tour state derives from one progress
 * value p in [0, 1], split into equal chapters. Chapter boundaries
 * pulse a fade-through-background overlay, the census chapter is
 * reached by a scan ramp across its boundary, and the final
 * 1 - LOOP_FADE_START of progress fades back to the background so
 * the sequence loops onto its first frame. Pure: same p, same state.
 */
export function driveProgress(p: number): TourProgress {
  const progress = clamp01(p);
  const scaled = progress * CHAPTER_COUNT;
  const chapter = Math.min(CHAPTER_COUNT - 1, Math.floor(scaled));
  const local = progress >= 1 ? 1 : scaled - Math.floor(scaled);
  const scanAmount =
    smoothstep(0.47, 0.53, progress) * (1 - smoothstep(0.72, 0.78, progress));
  let fadeOpacity = 0;
  for (let index = 1; index < CHAPTER_COUNT; index += 1) {
    const boundary = index / CHAPTER_COUNT;
    fadeOpacity = Math.max(
      fadeOpacity,
      1 - smoothstep(0, BOUNDARY_FADE_WIDTH, Math.abs(progress - boundary)),
    );
  }
  if (progress > LOOP_FADE_START) {
    fadeOpacity = Math.max(fadeOpacity, (progress - LOOP_FADE_START) / (1 - LOOP_FADE_START));
  }
  return { chapter, local, scanAmount, fadeOpacity };
}
```

## Ribbon reveal — the intent ribbon as a function of a slice

The signature element: a tube along a sampled route whose revealed slice is addressed by fractions, rebuilt only when the slice changes.

File: `docs/snippets/ribbon-reveal.ts`

```ts
import {
  CatmullRomCurve3,
  type Group,
  Mesh,
  MeshBasicMaterial,
  TubeGeometry,
  type Vector3,
} from "three";

const RIBBON_RADIUS = 0.045;
const RIBBON_SEGMENTS = 40;

export interface Ribbon {
  /** Reveal the route slice between fractions `from` and `to`. */
  readonly reveal: (from: number, to: number) => void;
  readonly dispose: () => void;
}

/**
 * Intent ribbon: a tube along a sampled route, rebuilt only when the
 * revealed slice's point count changes. The caller samples the route
 * once (route.getSpacedPoints) and passes the samples in; reveal
 * fractions address that sampling, so the ribbon is a pure function
 * of (from, to) — scrubbing backwards unreveals it exactly.
 */
export function createRibbon(
  parent: Group,
  samples: readonly Vector3[],
  color: number,
): Ribbon {
  const material = new MeshBasicMaterial({ color });
  let mesh: Mesh | null = null;
  let lastCount = -1;
  const reveal = (from: number, to: number): void => {
    const last = samples.length - 1;
    const startIndex = Math.min(last, Math.max(0, Math.floor(from * last)));
    const endIndex = Math.min(last, Math.max(0, Math.ceil(to * last)));
    const count = endIndex - startIndex + 1;
    if (count < 2) {
      if (mesh !== null) {
        mesh.visible = false;
      }
      return;
    }
    if (mesh !== null && count === lastCount) {
      mesh.visible = true;
      return;
    }
    lastCount = count;
    const points: Vector3[] = [];
    for (let index = startIndex; index <= endIndex; index += 1) {
      const point = samples[index];
      if (point !== undefined) {
        points.push(point.clone());
      }
    }
    const geometry = new TubeGeometry(
      new CatmullRomCurve3(points),
      RIBBON_SEGMENTS,
      RIBBON_RADIUS,
      8,
      false,
    );
    if (mesh === null) {
      mesh = new Mesh(geometry, material);
      parent.add(mesh);
    } else {
      mesh.geometry.dispose();
      mesh.geometry = geometry;
    }
    mesh.visible = true;
  };
  const dispose = (): void => {
    if (mesh !== null) {
      mesh.geometry.dispose();
      parent.remove(mesh);
    }
    material.dispose();
  };
  return { reveal, dispose };
}
```

## Scan swap — material inversion on the same geometry

The mid-tour inversion: a pre-built Points twin of the clay group, swapped by a colour lerp and a visibility toggle at the midpoint.

File: `docs/snippets/scan-swap.ts`

```ts
import { Color, Group, Mesh, Points, PointsMaterial, type Scene } from "three";

const SCAN_POINT_SIZE = 0.035;
const COLOR_BG_DAY = new Color(0xe8edf5);
const COLOR_BG_SCAN = new Color(0x04122e);

export interface ScanSwap {
  /** The pre-built scan twin; add it to the scene once. */
  readonly scanGroup: Group;
  /**
   * Apply a scan amount in [0, 1]: lerps the scene background (and
   * fog) between the day and scan colours and swaps clay for points
   * at the midpoint. Same geometry on both sides — a material
   * inversion, never a rebuild.
   */
  readonly apply: (scene: Scene, clayGroup: Group, amount: number) => void;
  readonly dispose: () => void;
}

/**
 * Scan swap: build the scan twin once, up front — every clay mesh
 * becomes a Points cloud sampled from its own geometry at the same
 * transform (meshes flagged userData.scanExclude, e.g. a moving
 * token, are skipped; scan mode draws its own ghost for those).
 * Swapping is then a visibility toggle plus a colour lerp, so it can
 * be driven per-frame from the same progress value as everything else.
 */
export function createScanSwap(source: Group): ScanSwap {
  const scanGroup = new Group();
  const material = new PointsMaterial({ color: 0xffffff, size: SCAN_POINT_SIZE });
  const background = new Color();
  source.traverse((object) => {
    if (object instanceof Mesh && object.userData.scanExclude !== true) {
      const points = new Points(object.geometry, material);
      points.position.copy(object.position);
      points.rotation.copy(object.rotation);
      points.scale.copy(object.scale);
      scanGroup.add(points);
    }
  });
  const apply = (scene: Scene, clayGroup: Group, amount: number): void => {
    const clamped = Math.min(1, Math.max(0, amount));
    background.lerpColors(COLOR_BG_DAY, COLOR_BG_SCAN, clamped);
    scene.background = background;
    scene.fog?.color.copy(background);
    clayGroup.visible = clamped < 0.5;
    scanGroup.visible = clamped >= 0.5;
  };
  const dispose = (): void => {
    material.dispose();
    scanGroup.clear();
  };
  return { scanGroup, apply, dispose };
}
```

## Hotspot projection — the annotation layer

DOM glyphs pinned to 3D anchors: projected every frame, hidden when their anchor goes behind the camera.

File: `docs/snippets/hotspot-projection.ts`

```ts
import { type Camera, type Object3D, Vector3 } from "three";

export interface HotspotBinding {
  readonly anchor: Object3D;
  readonly element: HTMLElement;
}

const projected = new Vector3();

/**
 * Hotspot projection: each frame, project every hotspot's 3D anchor
 * to screen space and position its DOM glyph. Anchors are plain
 * Object3D children of the scene objects they annotate, so they ride
 * the same transforms as the geometry. Anchors behind the camera
 * (projected z > 1) hide their glyph instead of mirroring it.
 * Call after camera moves, before render; the container size is the
 * coordinate space the glyphs are positioned in.
 */
export function projectHotspots(
  bindings: readonly HotspotBinding[],
  camera: Camera,
  width: number,
  height: number,
): void {
  for (const binding of bindings) {
    projected.setFromMatrixPosition(binding.anchor.matrixWorld).project(camera);
    if (projected.z > 1) {
      binding.element.hidden = true;
      continue;
    }
    binding.element.hidden = false;
    binding.element.style.left = `${((projected.x * 0.5 + 0.5) * width).toFixed(1)}px`;
    binding.element.style.top = `${((-projected.y * 0.5 + 0.5) * height).toFixed(1)}px`;
  }
}
```
