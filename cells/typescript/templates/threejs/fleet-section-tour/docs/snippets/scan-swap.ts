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
