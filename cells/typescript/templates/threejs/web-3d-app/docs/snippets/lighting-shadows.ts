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
