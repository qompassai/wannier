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
