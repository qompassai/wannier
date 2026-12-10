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
