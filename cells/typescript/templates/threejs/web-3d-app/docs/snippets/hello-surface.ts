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
