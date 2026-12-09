import {
  AmbientLight,
  BoxGeometry,
  Clock,
  Color,
  DirectionalLight,
  Mesh,
  MeshStandardMaterial,
  PCFSoftShadowMap,
  PerspectiveCamera,
  PlaneGeometry,
  Scene,
  TorusKnotGeometry,
  WebGLRenderer,
} from "three";

// Bounded scene contract: every numeric domain is named and clamped.
const FOV_DEGREES = 45;
const NEAR_PLANE = 0.1;
const FAR_PLANE = 100;
const CAMERA_DISTANCE = 6;
const PIXEL_RATIO_MAX = 2;
const DELTA_SECONDS_MAX = 0.05;
const ROTATION_RADIANS_PER_SECOND = 0.6;

interface SceneHandles {
  readonly renderer: WebGLRenderer;
  readonly dispose: () => void;
}

function requireElement(id: string): HTMLElement {
  const element = document.getElementById(id);
  if (element === null) {
    throw new Error(`Missing required element #${id}`);
  }
  return element;
}

function showError(errorElement: HTMLElement, error: unknown): void {
  const message = error instanceof Error ? error.message : "Unknown startup error";
  errorElement.textContent = `Failed to start the 3D scene: ${message}`;
  errorElement.hidden = false;
  document.documentElement.dataset.threeError = "true";
}

function createScene(container: HTMLElement, status: HTMLElement): SceneHandles {
  const renderer = new WebGLRenderer({ antialias: true, powerPreference: "high-performance" });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, PIXEL_RATIO_MAX));
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFSoftShadowMap;
  container.appendChild(renderer.domElement);

  const scene = new Scene();
  scene.background = new Color(0x0b0e13);

  const camera = new PerspectiveCamera(FOV_DEGREES, 1, NEAR_PLANE, FAR_PLANE);
  camera.position.set(CAMERA_DISTANCE, CAMERA_DISTANCE * 0.6, CAMERA_DISTANCE);
  camera.lookAt(0, 0.5, 0);

  const ambient = new AmbientLight(0xffffff, 0.35);
  scene.add(ambient);

  const keyLight = new DirectionalLight(0xffffff, 2.2);
  keyLight.position.set(4, 6, 3);
  keyLight.castShadow = true;
  keyLight.shadow.mapSize.set(1024, 1024);
  scene.add(keyLight);

  const ground = new Mesh(
    new PlaneGeometry(12, 12),
    new MeshStandardMaterial({ color: 0x1a2230, roughness: 0.95 }),
  );
  ground.rotation.x = -Math.PI / 2;
  ground.receiveShadow = true;
  scene.add(ground);

  const cube = new Mesh(
    new BoxGeometry(1.2, 1.2, 1.2),
    new MeshStandardMaterial({ color: 0x4f8ff7, roughness: 0.35, metalness: 0.1 }),
  );
  cube.position.set(-1.1, 0.6, 0);
  cube.castShadow = true;
  scene.add(cube);

  const knot = new Mesh(
    new TorusKnotGeometry(0.55, 0.18, 128, 24),
    new MeshStandardMaterial({ color: 0xf7b955, roughness: 0.3, metalness: 0.25 }),
  );
  knot.position.set(1.2, 0.85, 0);
  knot.castShadow = true;
  scene.add(knot);

  const resize = (): void => {
    const width = container.clientWidth;
    const height = container.clientHeight;
    if (width <= 0 || height <= 0) {
      return;
    }
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    renderer.setSize(width, height, false);
  };
  resize();
  window.addEventListener("resize", resize);

  const clock = new Clock();
  let firstFrameRendered = false;
  renderer.setAnimationLoop(() => {
    // Clamp the frame delta so a backgrounded tab cannot teleport the scene.
    const deltaSeconds = Math.min(clock.getDelta(), DELTA_SECONDS_MAX);
    cube.rotation.y += ROTATION_RADIANS_PER_SECOND * deltaSeconds;
    cube.rotation.x += ROTATION_RADIANS_PER_SECOND * 0.5 * deltaSeconds;
    knot.rotation.y -= ROTATION_RADIANS_PER_SECOND * 0.75 * deltaSeconds;
    renderer.render(scene, camera);
    if (!firstFrameRendered) {
      firstFrameRendered = true;
      // Ready marker: set only after the first real frame has rendered.
      document.documentElement.dataset.threeReady = "true";
      status.textContent = "Scene ready.";
    }
  });

  const dispose = (): void => {
    renderer.setAnimationLoop(null);
    window.removeEventListener("resize", resize);
    scene.traverse((object) => {
      if (object instanceof Mesh) {
        object.geometry.dispose();
        const material = object.material;
        if (Array.isArray(material)) {
          for (const entry of material) {
            entry.dispose();
          }
        } else {
          material.dispose();
        }
      }
    });
    renderer.dispose();
    renderer.domElement.remove();
  };
  return { renderer, dispose };
}

function main(): void {
  const container = requireElement("app");
  const status = requireElement("status");
  const errorElement = requireElement("error");
  try {
    const handles = createScene(container, status);
    window.addEventListener("pagehide", () => handles.dispose(), { once: true });
  } catch (error) {
    status.textContent = "Startup failed.";
    showError(errorElement, error);
  }
}

main();
