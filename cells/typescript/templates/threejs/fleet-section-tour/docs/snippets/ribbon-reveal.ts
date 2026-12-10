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
