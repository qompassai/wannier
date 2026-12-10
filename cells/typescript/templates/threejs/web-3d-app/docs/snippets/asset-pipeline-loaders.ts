import type { Group, Scene, WebGLRenderer } from "three";
import { MeshoptDecoder } from "three/addons/libs/meshopt_decoder.module.js";
import { DRACOLoader } from "three/addons/loaders/DRACOLoader.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { KTX2Loader } from "three/addons/loaders/KTX2Loader.js";

const MODEL_URL_LENGTH_MAX = 2048;

export interface PipelineLoaders {
  readonly gltfLoader: GLTFLoader;
  readonly dispose: () => void;
}

/**
 * Loader wiring for gltf-transform output (see docs/ASSET-PIPELINE.md).
 * The pipeline's `inspect` report names the extensions a file requires;
 * each required extension maps to one piece of wiring here:
 * KHR_draco_mesh_compression → DRACOLoader, EXT_meshopt_compression →
 * MeshoptDecoder, KHR_texture_basisu → KTX2Loader. A missing piece
 * throws at load time, so wire all three once and share them.
 *
 * At the cell pin (three 0.187.0) both decoders resolve from the
 * three package itself — DRACOLoader's default decoder paths and
 * KTX2Loader's default transcoder path are package-relative — so no
 * setDecoderPath / setTranscoderPath call appears here. Call one only
 * when self-hosting those files, and pin it to the shipped release.
 *
 * One KTX2Loader is created for the app and shared: each active
 * instance loads its own transcoder and worker pool. detectSupport
 * must run against the live renderer before the first KTX2 load.
 * The caller owns the renderer; dispose releases the loaders only.
 */
export function createPipelineLoaders(renderer: WebGLRenderer): PipelineLoaders {
  const dracoLoader = new DRACOLoader();
  const ktx2Loader = new KTX2Loader().detectSupport(renderer);
  const gltfLoader = new GLTFLoader()
    .setDRACOLoader(dracoLoader)
    .setMeshoptDecoder(MeshoptDecoder)
    .setKTX2Loader(ktx2Loader);
  const dispose = (): void => {
    dracoLoader.dispose();
    ktx2Loader.dispose();
  };
  return { gltfLoader, dispose };
}

/**
 * Load a pipeline-produced model with the shared loaders and add it
 * to the scene. Same URL discipline as docs/snippets/gltf-loading.ts:
 * the URL is runtime input, length-bounded and non-empty before any
 * network or parse work starts. KHR_mesh_quantization attributes,
 * EXT_mesh_gpu_instancing batches, and WebP / AVIF textures need no
 * wiring — GLTFLoader and the browser handle them as they arrive.
 */
export async function loadPipelineModel(
  loaders: PipelineLoaders,
  url: string,
  scene: Scene,
): Promise<Group> {
  if (url.length === 0 || url.length > MODEL_URL_LENGTH_MAX) {
    throw new Error(`Model URL length must be 1..${MODEL_URL_LENGTH_MAX} characters`);
  }
  const gltf = await loaders.gltfLoader.loadAsync(url);
  scene.add(gltf.scene);
  return gltf.scene;
}
