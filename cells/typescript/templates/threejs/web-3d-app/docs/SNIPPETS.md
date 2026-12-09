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
