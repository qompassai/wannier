import { Timer, type WebGLRenderer } from "three";

const SAMPLE_WINDOW_FRAMES = 60;

export interface FrameSample {
  readonly callsPerRender: number;
  readonly trianglesPerRender: number;
  readonly geometries: number;
  readonly textures: number;
  readonly programs: number;
  readonly frameMilliseconds: number;
}

export interface FrameSampler {
  /** Call once per frame, after the frame's last render() call. */
  readonly sample: () => FrameSample | null;
  readonly dispose: () => void;
}

/**
 * Frame measurement discipline (see docs/PERFORMANCE.md): renderer.info
 * counters reset at the start of every render() while info.autoReset
 * is on (the default), so they are read after the frame's last
 * render() and describe that render — shadow passes included. Single
 * frames jitter too much to compare, so samples average over a
 * window of SAMPLE_WINDOW_FRAMES frames and sample() returns null
 * until a window completes. The Timer interval never drops below
 * one display refresh, so it shows dropped frames, not headroom;
 * memory counters count uploads, not bytes, and drop as dispose()
 * runs. The caller owns the renderer and the render loop.
 */
export function createFrameSampler(renderer: WebGLRenderer): FrameSampler {
  const timer = new Timer();
  timer.connect(document);
  let calls = 0;
  let triangles = 0;
  let intervalSeconds = 0;
  let frames = 0;
  const sample = (): FrameSample | null => {
    timer.update();
    intervalSeconds += timer.getDelta();
    calls += renderer.info.render.calls;
    triangles += renderer.info.render.triangles;
    frames += 1;
    if (frames < SAMPLE_WINDOW_FRAMES) {
      return null;
    }
    const result: FrameSample = {
      callsPerRender: calls / frames,
      trianglesPerRender: triangles / frames,
      geometries: renderer.info.memory.geometries,
      textures: renderer.info.memory.textures,
      programs: renderer.info.programs?.length ?? 0,
      frameMilliseconds: (intervalSeconds / frames) * 1000,
    };
    calls = 0;
    triangles = 0;
    intervalSeconds = 0;
    frames = 0;
    return result;
  };
  const dispose = (): void => {
    timer.disconnect();
  };
  return { sample, dispose };
}
