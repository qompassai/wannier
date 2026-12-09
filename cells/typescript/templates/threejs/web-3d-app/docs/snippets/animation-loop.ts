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
