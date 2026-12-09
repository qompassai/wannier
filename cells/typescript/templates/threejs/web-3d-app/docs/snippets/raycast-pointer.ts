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
