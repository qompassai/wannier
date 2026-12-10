// Pure progress helpers for the section tour.
//
// Every function here is a pure function of its arguments: the tour's
// scene state is derived from a single progress value p in [0, 1],
// split into CHAPTER_COUNT equal chapters. No clocks, no DOM, no
// three.js — this module is unit-testable in isolation.

export const CHAPTER_COUNT = 4;

/** Clamp `value` into the closed interval [min, max]. */
export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

/** Linear interpolation from `a` to `b` by fraction `t` (unclamped). */
export function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

/** Smoothstep easing: 0 at x <= edge0, 1 at x >= edge1, smooth between. */
export function smoothstep(edge0: number, edge1: number, x: number): number {
  const t = clamp((x - edge0) / (edge1 - edge0), 0, 1);
  return t * t * (3 - 2 * t);
}

/** Cubic ease-in-out over t in [0, 1]. */
export function easeInOutCubic(t: number): number {
  const x = clamp(t, 0, 1);
  return x < 0.5 ? 4 * x * x * x : 1 - (-2 * x + 2) ** 3 / 2;
}

/** Index (0-based) of the chapter that progress `p` falls in. */
export function chapterIndexAt(p: number): number {
  const scaled = clamp(p, 0, 1) * CHAPTER_COUNT;
  return Math.min(CHAPTER_COUNT - 1, Math.floor(scaled));
}

/** Progress within the current chapter, in [0, 1]. */
export function chapterLocalAt(p: number): number {
  const clamped = clamp(p, 0, 1);
  if (clamped >= 1) {
    return 1;
  }
  const scaled = clamped * CHAPTER_COUNT;
  return scaled - Math.floor(scaled);
}

/** Progress value at the start of chapter `index`. */
export function chapterStartAt(index: number): number {
  return clamp(index, 0, CHAPTER_COUNT - 1) / CHAPTER_COUNT;
}
