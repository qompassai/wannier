# Snippets

Idiomatic fragments for this template, pinned to the same versions as
the payload (`three` 0.187.0, `@types/three` 0.187.0, TypeScript
7.0.2). Each snippet below is a file under `docs/snippets/` with
identical contents, and every file typechecks against the pin with
the rendered project's toolchain (`tsc --noEmit`) — that is the
snippet gate.

The first two are the tasks the template's own hello-surface touches;
the rest are the next three things every project does next.

## Hello surface — renderer, camera, one mesh, one render

File: `docs/snippets/hello-surface.ts`

```ts
import {
  BoxGeometry,
  Color,
  Mesh,
  MeshStandardMaterial,
  PerspectiveCamera,
  Scene,
  WebGLRenderer,
} from "three";

export interface HelloSurface {
  readonly renderer: WebGLRenderer;
  readonly dispose: () => void;
}

/**
 * The hello surface: renderer + camera + one lit-by-material mesh,
 * rendered once. No work happens on import; the caller owns disposal.
 */
export function createHelloSurface(container: HTMLElement): HelloSurface {
  const renderer = new WebGLRenderer({ antialias: true });
  renderer.setSize(container.clientWidth, container.clientHeight, false);
  container.appendChild(renderer.domElement);

  const scene = new Scene();
  scene.background = new Color(0x0b0e13);

  const camera = new PerspectiveCamera(
    45,
    container.clientWidth / container.clientHeight,
    0.1,
    100,
  );
  camera.position.set(3, 2, 3);
  camera.lookAt(0, 0, 0);

  const cube = new Mesh(
    new BoxGeometry(1, 1, 1),
    new MeshStandardMaterial({ color: 0x4f8ff7, roughness: 0.4 }),
  );
  scene.add(cube);
  renderer.render(scene, camera);

  const dispose = (): void => {
    cube.geometry.dispose();
    cube.material.dispose();
    renderer.dispose();
    renderer.domElement.remove();
  };
  return { renderer, dispose };
}
```

## Animation-loop discipline — clamped delta, owned teardown

File: `docs/snippets/animation-loop.ts`

```ts
import { Clock, type PerspectiveCamera, type Scene, type WebGLRenderer } from "three";

const DELTA_SECONDS_MAX = 0.05;

/**
 * Animation-loop discipline: one owner for the loop, the frame delta
 * clamped to DELTA_SECONDS_MAX so a backgrounded tab cannot teleport
 * the scene, and teardown that stops the loop before anything else.
 * Returns the dispose function; call it exactly once.
 */
export function startAnimationLoop(
  renderer: WebGLRenderer,
  scene: Scene,
  camera: PerspectiveCamera,
  update: (deltaSeconds: number, elapsedSeconds: number) => void,
): () => void {
  const clock = new Clock();
  renderer.setAnimationLoop(() => {
    const deltaSeconds = Math.min(clock.getDelta(), DELTA_SECONDS_MAX);
    update(deltaSeconds, clock.elapsedTime);
    renderer.render(scene, camera);
  });
  return (): void => {
    renderer.setAnimationLoop(null);
    clock.stop();
  };
}
```

## GLTF loading — bounded URL, shadows on, added to the scene

File: `docs/snippets/gltf-loading.ts`

```ts
import { type Group, Mesh, type Scene } from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";

const MODEL_URL_LENGTH_MAX = 2048;

/**
 * Load a glTF/GLB model from a same-origin or bundled URL and add it
 * to the scene. The URL is runtime input: it is length-bounded and
 * must be non-empty before any network or parse work starts. Serve
 * models from your own static assets — never a runtime CDN.
 */
export async function loadGltfModel(url: string, scene: Scene): Promise<Group> {
  if (url.length === 0 || url.length > MODEL_URL_LENGTH_MAX) {
    throw new Error(`Model URL length must be 1..${MODEL_URL_LENGTH_MAX} characters`);
  }
  const loader = new GLTFLoader();
  const gltf = await loader.loadAsync(url);
  gltf.scene.traverse((object) => {
    if (object instanceof Mesh) {
      object.castShadow = true;
      object.receiveShadow = true;
    }
  });
  scene.add(gltf.scene);
  return gltf.scene;
}
```

## Raycast pointer interaction — nearest hit on pointerdown

File: `docs/snippets/raycast-pointer.ts`

```ts
import {
  type Camera,
  type Object3D,
  Raycaster,
  Vector2,
} from "three";

export interface PointerPick {
  readonly object: Object3D;
  readonly distance: number;
}

/**
 * Raycast pointer interaction: pointerdown on the canvas is converted
 * to normalized device coordinates, raycast against a bounded target
 * list, and the nearest hit is reported. The returned function
 * removes the listener; the caller owns it.
 */
export function attachPointerPicking(
  canvas: HTMLElement,
  camera: Camera,
  targets: readonly Object3D[],
  onPick: (pick: PointerPick) => void,
): () => void {
  const raycaster = new Raycaster();
  const pointer = new Vector2();
  const onPointerDown = (event: PointerEvent): void => {
    const rect = canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) {
      return;
    }
    pointer.set(
      ((event.clientX - rect.left) / rect.width) * 2 - 1,
      -((event.clientY - rect.top) / rect.height) * 2 + 1,
    );
    raycaster.setFromCamera(pointer, camera);
    const hits = raycaster.intersectObjects([...targets], true);
    const first = hits[0];
    if (first !== undefined) {
      onPick({ object: first.object, distance: first.distance });
    }
  };
  canvas.addEventListener("pointerdown", onPointerDown);
  return (): void => {
    canvas.removeEventListener("pointerdown", onPointerDown);
  };
}
```

## Lighting and shadows — rig with a bounded shadow budget

File: `docs/snippets/lighting-shadows.ts`

```ts
import { AmbientLight, DirectionalLight, HemisphereLight, type Scene } from "three";

const SHADOW_MAP_SIZE = 1024;
const SHADOW_CAMERA_BOUND = 8;

export interface LightingRig {
  readonly keyLight: DirectionalLight;
  readonly dispose: () => void;
}

/**
 * Lighting and shadows: a hemisphere fill for base illumination, a
 * low ambient floor, and one shadow-casting key light with a bounded
 * shadow camera and a fixed map size (a named budget, not a default
 * left to chance). Meshes opt in with castShadow / receiveShadow.
 */
export function addLightingRig(scene: Scene): LightingRig {
  const hemisphere = new HemisphereLight(0xdfeaff, 0x1a140d, 0.5);
  scene.add(hemisphere);

  const ambient = new AmbientLight(0xffffff, 0.25);
  scene.add(ambient);

  const keyLight = new DirectionalLight(0xffffff, 2.2);
  keyLight.position.set(4, 6, 3);
  keyLight.castShadow = true;
  keyLight.shadow.mapSize.set(SHADOW_MAP_SIZE, SHADOW_MAP_SIZE);
  keyLight.shadow.camera.left = -SHADOW_CAMERA_BOUND;
  keyLight.shadow.camera.right = SHADOW_CAMERA_BOUND;
  keyLight.shadow.camera.top = SHADOW_CAMERA_BOUND;
  keyLight.shadow.camera.bottom = -SHADOW_CAMERA_BOUND;
  scene.add(keyLight);

  const dispose = (): void => {
    scene.remove(keyLight, ambient, hemisphere);
    keyLight.shadow.map?.dispose();
    keyLight.dispose();
  };
  return { keyLight, dispose };
}
```

## Asset-pipeline loaders — wiring for compressed glTF output

The next three fragments come from the asset-pipeline and
performance sections (`docs/ASSET-PIPELINE.md`,
`docs/PERFORMANCE.md`), added 2026-12-09.

File: `docs/snippets/asset-pipeline-loaders.ts`

```ts
import type { Group, Scene, WebGLRenderer } from "three";
import { MeshoptDecoder } from "three/addons/libs/meshopt_decoder.module.js";
import { DRACOLoader } from "three/addons/loaders/DRACOLoader.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { KTX2Loader } from "three/addons/loaders/KTX2Loader.js";

const MODEL_URL_LENGTH_MAX = 2048;

export interface PipelineLoaders {
  readonly gltfLoader: GLTFLoader;
  readonly dispose: () => void;
}

/**
 * Loader wiring for gltf-transform output (see docs/ASSET-PIPELINE.md).
 * The pipeline's `inspect` report names the extensions a file requires;
 * each required extension maps to one piece of wiring here:
 * KHR_draco_mesh_compression → DRACOLoader, EXT_meshopt_compression →
 * MeshoptDecoder, KHR_texture_basisu → KTX2Loader. A missing piece
 * throws at load time, so wire all three once and share them.
 *
 * At the cell pin (three 0.187.0) both decoders resolve from the
 * three package itself — DRACOLoader's default decoder paths and
 * KTX2Loader's default transcoder path are package-relative — so no
 * setDecoderPath / setTranscoderPath call appears here. Call one only
 * when self-hosting those files, and pin it to the shipped release.
 *
 * One KTX2Loader is created for the app and shared: each active
 * instance loads its own transcoder and worker pool. detectSupport
 * must run against the live renderer before the first KTX2 load.
 * The caller owns the renderer; dispose releases the loaders only.
 */
export function createPipelineLoaders(renderer: WebGLRenderer): PipelineLoaders {
  const dracoLoader = new DRACOLoader();
  const ktx2Loader = new KTX2Loader().detectSupport(renderer);
  const gltfLoader = new GLTFLoader()
    .setDRACOLoader(dracoLoader)
    .setMeshoptDecoder(MeshoptDecoder)
    .setKTX2Loader(ktx2Loader);
  const dispose = (): void => {
    dracoLoader.dispose();
    ktx2Loader.dispose();
  };
  return { gltfLoader, dispose };
}

/**
 * Load a pipeline-produced model with the shared loaders and add it
 * to the scene. Same URL discipline as docs/snippets/gltf-loading.ts:
 * the URL is runtime input, length-bounded and non-empty before any
 * network or parse work starts. KHR_mesh_quantization attributes,
 * EXT_mesh_gpu_instancing batches, and WebP / AVIF textures need no
 * wiring — GLTFLoader and the browser handle them as they arrive.
 */
export async function loadPipelineModel(
  loaders: PipelineLoaders,
  url: string,
  scene: Scene,
): Promise<Group> {
  if (url.length === 0 || url.length > MODEL_URL_LENGTH_MAX) {
    throw new Error(`Model URL length must be 1..${MODEL_URL_LENGTH_MAX} characters`);
  }
  const gltf = await loaders.gltfLoader.loadAsync(url);
  scene.add(gltf.scene);
  return gltf.scene;
}
```

## Performance measurement — renderer.info, read after render

File: `docs/snippets/performance-info.ts`

```ts
import { Timer, type WebGLRenderer } from "three";

const SAMPLE_WINDOW_FRAMES = 60;

export interface FrameSample {
  readonly callsPerRender: number;
  readonly trianglesPerRender: number;
  readonly geometries: number;
  readonly textures: number;
  readonly programs: number;
  readonly frameMilliseconds: number;
}

export interface FrameSampler {
  /** Call once per frame, after the frame's last render() call. */
  readonly sample: () => FrameSample | null;
  readonly dispose: () => void;
}

/**
 * Frame measurement discipline (see docs/PERFORMANCE.md): renderer.info
 * counters reset at the start of every render() while info.autoReset
 * is on (the default), so they are read after the frame's last
 * render() and describe that render — shadow passes included. Single
 * frames jitter too much to compare, so samples average over a
 * window of SAMPLE_WINDOW_FRAMES frames and sample() returns null
 * until a window completes. The Timer interval never drops below
 * one display refresh, so it shows dropped frames, not headroom;
 * memory counters count uploads, not bytes, and drop as dispose()
 * runs. The caller owns the renderer and the render loop.
 */
export function createFrameSampler(renderer: WebGLRenderer): FrameSampler {
  const timer = new Timer();
  timer.connect(document);
  let calls = 0;
  let triangles = 0;
  let intervalSeconds = 0;
  let frames = 0;
  const sample = (): FrameSample | null => {
    timer.update();
    intervalSeconds += timer.getDelta();
    calls += renderer.info.render.calls;
    triangles += renderer.info.render.triangles;
    frames += 1;
    if (frames < SAMPLE_WINDOW_FRAMES) {
      return null;
    }
    const result: FrameSample = {
      callsPerRender: calls / frames,
      trianglesPerRender: triangles / frames,
      geometries: renderer.info.memory.geometries,
      textures: renderer.info.memory.textures,
      programs: renderer.info.programs?.length ?? 0,
      frameMilliseconds: (intervalSeconds / frames) * 1000,
    };
    calls = 0;
    triangles = 0;
    intervalSeconds = 0;
    frames = 0;
    return result;
  };
  const dispose = (): void => {
    timer.disconnect();
  };
  return { sample, dispose };
}
```

## Instancing — many repeats, one draw call

File: `docs/snippets/instancing.ts`

```ts
import { ConeGeometry, InstancedMesh, MeshStandardMaterial, Object3D, type Scene } from "three";

const INSTANCE_COUNT_MAX = 100_000;
const GRID_SPACING = 2.5;
const CONE_RADIUS = 0.5;
const CONE_HEIGHT = 2;

export interface InstancedRepeats {
  readonly instancedMesh: InstancedMesh;
  readonly dispose: () => void;
}

/**
 * Draw-call reduction by instancing (see docs/PERFORMANCE.md): one
 * geometry drawn `count` times with per-instance transforms costs
 * one draw call. Placement here is a deterministic grid — a template
 * snippet renders the same scene on every machine. Culling tests a
 * single sphere around all instances, so the whole set draws
 * whenever that sphere touches the view; computeBoundingSphere()
 * sizes it from the placed instances, and after any later instance
 * move it must be called again (with instanceMatrix.needsUpdate set)
 * or the stale sphere culls wrongly. The count is bounded before
 * any allocation happens.
 */
export function addInstancedRepeats(scene: Scene, count: number): InstancedRepeats {
  if (!Number.isInteger(count) || count < 1 || count > INSTANCE_COUNT_MAX) {
    throw new Error(`Instance count must be an integer in 1..${INSTANCE_COUNT_MAX}`);
  }
  const geometry = new ConeGeometry(CONE_RADIUS, CONE_HEIGHT, 6);
  const material = new MeshStandardMaterial({ color: 0x7fb069, roughness: 0.6 });
  const instancedMesh = new InstancedMesh(geometry, material, count);
  const placement = new Object3D();
  const columns = Math.ceil(Math.sqrt(count));
  for (let index = 0; index < count; index += 1) {
    const column = index % columns;
    const row = Math.floor(index / columns);
    placement.position.set(
      (column - columns / 2) * GRID_SPACING,
      CONE_HEIGHT / 2,
      (row - columns / 2) * GRID_SPACING,
    );
    placement.updateMatrix();
    instancedMesh.setMatrixAt(index, placement.matrix);
  }
  instancedMesh.instanceMatrix.needsUpdate = true;
  instancedMesh.computeBoundingSphere();
  scene.add(instancedMesh);
  const dispose = (): void => {
    scene.remove(instancedMesh);
    geometry.dispose();
    material.dispose();
    instancedMesh.dispose();
  };
  return { instancedMesh, dispose };
}
```
