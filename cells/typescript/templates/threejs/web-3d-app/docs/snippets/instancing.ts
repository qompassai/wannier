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
