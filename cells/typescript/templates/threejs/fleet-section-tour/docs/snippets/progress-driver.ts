const CHAPTER_COUNT = 4;
const BOUNDARY_FADE_WIDTH = 0.03;
const LOOP_FADE_START = 0.97;

export interface TourProgress {
  /** Chapter index in 0..CHAPTER_COUNT-1. */
  readonly chapter: number;
  /** Progress within the chapter, in [0, 1]. */
  readonly local: number;
  /** Scan-mode amount: 0 in clay chapters, 1 in the census chapter. */
  readonly scanAmount: number;
  /** Fade-through-background overlay opacity, in [0, 1]. */
  readonly fadeOpacity: number;
}

function clamp01(value: number): number {
  return Math.min(1, Math.max(0, value));
}

function smoothstep(edge0: number, edge1: number, x: number): number {
  const t = clamp01((x - edge0) / (edge1 - edge0));
  return t * t * (3 - 2 * t);
}

/**
 * Progress driver: the whole tour state derives from one progress
 * value p in [0, 1], split into equal chapters. Chapter boundaries
 * pulse a fade-through-background overlay, the census chapter is
 * reached by a scan ramp across its boundary, and the final
 * 1 - LOOP_FADE_START of progress fades back to the background so
 * the sequence loops onto its first frame. Pure: same p, same state.
 */
export function driveProgress(p: number): TourProgress {
  const progress = clamp01(p);
  const scaled = progress * CHAPTER_COUNT;
  const chapter = Math.min(CHAPTER_COUNT - 1, Math.floor(scaled));
  const local = progress >= 1 ? 1 : scaled - Math.floor(scaled);
  const scanAmount =
    smoothstep(0.47, 0.53, progress) * (1 - smoothstep(0.72, 0.78, progress));
  let fadeOpacity = 0;
  for (let index = 1; index < CHAPTER_COUNT; index += 1) {
    const boundary = index / CHAPTER_COUNT;
    fadeOpacity = Math.max(
      fadeOpacity,
      1 - smoothstep(0, BOUNDARY_FADE_WIDTH, Math.abs(progress - boundary)),
    );
  }
  if (progress > LOOP_FADE_START) {
    fadeOpacity = Math.max(fadeOpacity, (progress - LOOP_FADE_START) / (1 - LOOP_FADE_START));
  }
  return { chapter, local, scanAmount, fadeOpacity };
}
