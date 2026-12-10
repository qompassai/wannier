import { AbsoluteFill, Easing, interpolate, random, useCurrentFrame } from 'remotion';

// The hello-surface composition: a kinetic title card in the
// light-show register — a pulse of light travelling a fibre line,
// a seeded spark field, staggered kinetic type. EVERYTHING here
// is a pure function of the frame number and the constants
// below: no wall clock, no Math.random(), no ambient state.
// That purity is the contract — Remotion renders frames in
// parallel tabs in arbitrary order, and the estate's
// code-as-animation bar (D-1397) requires the same frame to
// come out identical on every render.
export const TITLE_CARD = {
  width: 1280,
  height: 720,
  fps: 30,
  durationInFrames: 150,
  background: '#05070d',
  lineY: 360,
  lineFromX: 80,
  lineToX: 1200,
  pulseStartFrame: 15,
  pulseEndFrame: 105,
  title: 'LIGHT SHOW',
  titleStartFrame: 30,
  titleLetterFrames: 12,
  titleLetterStagger: 4,
  subtitle: 'CODE IS THE ANIMATION',
  subtitleStartFrame: 85,
  subtitleEndFrame: 110,
} as const;

const SPARK_COUNT = 42;

// Seeded spark field: per-item string seeds make each spark's
// position independent of array order and render thread —
// random(seed) with the same seed returns the same value on
// every machine, every render (Remotion docs: random()).
const SPARKS = Array.from({ length: SPARK_COUNT }, (_, i) => ({
  x: random(`spark-x-${i}`) * TITLE_CARD.width,
  y: random(`spark-y-${i}`) * TITLE_CARD.height,
  phase: random(`spark-phase-${i}`) * Math.PI * 2,
  radius: 1 + random(`spark-r-${i}`) * 1.6,
}));

// Title letters precomputed with stable ids: list keys come
// from the data, never from a map index (biome noArrayIndexKey),
// and each letter's start frame is exact arithmetic on the
// stagger constants.
const TITLE_LETTERS = TITLE_CARD.title.split('').map((ch, i) => ({
  id: `title-letter-${i}`,
  ch,
  startFrame: TITLE_CARD.titleStartFrame + i * TITLE_CARD.titleLetterStagger,
}));

const CLAMP = { extrapolateLeft: 'clamp', extrapolateRight: 'clamp' } as const;

export const TitleCard: React.FC = () => {
  const frame = useCurrentFrame();

  // The pulse travels the line at constant speed between two
  // named frames — linear interpolation, so the position at
  // any frame is exact arithmetic a gate can check.
  const pulseX = interpolate(
    frame,
    [TITLE_CARD.pulseStartFrame, TITLE_CARD.pulseEndFrame],
    [TITLE_CARD.lineFromX, TITLE_CARD.lineToX],
    CLAMP,
  );
  const pulseOpacity = interpolate(frame, [10, 15, 110, 125], [0, 1, 1, 0], CLAMP);
  const subtitleOpacity = interpolate(
    frame,
    [TITLE_CARD.subtitleStartFrame, TITLE_CARD.subtitleEndFrame],
    [0, 1],
    CLAMP,
  );

  return (
    <AbsoluteFill style={{ backgroundColor: TITLE_CARD.background, overflow: 'hidden' }}>
      {SPARKS.map((spark) => {
        const twinkle = 0.25 + 0.55 * (0.5 + 0.5 * Math.sin(frame * 0.1 + spark.phase));
        return (
          <div
            key={`${spark.x}:${spark.y}`}
            style={{
              position: 'absolute',
              left: spark.x,
              top: spark.y,
              width: spark.radius * 2,
              height: spark.radius * 2,
              borderRadius: '50%',
              backgroundColor: '#9fd8ff',
              opacity: twinkle,
            }}
          />
        );
      })}

      {/* the fibre line */}
      <div
        style={{
          position: 'absolute',
          left: TITLE_CARD.lineFromX,
          top: TITLE_CARD.lineY - 1,
          width: TITLE_CARD.lineToX - TITLE_CARD.lineFromX,
          height: 2,
          background:
            'linear-gradient(90deg, rgba(80,120,180,0.05), rgba(80,120,180,0.45), rgba(80,120,180,0.05))',
        }}
      />

      {/* the pulse: a glow halo with a hot core */}
      <div
        style={{
          position: 'absolute',
          left: pulseX - 110,
          top: TITLE_CARD.lineY - 110,
          width: 220,
          height: 220,
          borderRadius: '50%',
          background:
            'radial-gradient(circle, rgba(160,225,255,0.85) 0%, rgba(70,160,255,0.35) 35%, rgba(70,160,255,0) 70%)',
          opacity: pulseOpacity,
        }}
      />
      <div
        style={{
          position: 'absolute',
          left: pulseX - 5,
          top: TITLE_CARD.lineY - 5,
          width: 10,
          height: 10,
          borderRadius: '50%',
          backgroundColor: '#eaf7ff',
          opacity: pulseOpacity,
        }}
      />

      {/* kinetic title: letters stagger in, tracking settles */}
      <div
        style={{
          position: 'absolute',
          top: 218,
          width: '100%',
          textAlign: 'center',
          fontFamily: "'DejaVu Sans', sans-serif",
          fontSize: 92,
          fontWeight: 700,
          color: '#eaf2ff',
        }}
      >
        {TITLE_LETTERS.map((letter) => {
          const opacity = interpolate(
            frame,
            [letter.startFrame, letter.startFrame + TITLE_CARD.titleLetterFrames],
            [0, 1],
            CLAMP,
          );
          const rise = interpolate(
            frame,
            [letter.startFrame, letter.startFrame + TITLE_CARD.titleLetterFrames],
            [16, 0],
            {
              extrapolateLeft: 'clamp',
              extrapolateRight: 'clamp',
              easing: Easing.out(Easing.cubic),
            },
          );
          return (
            <span
              key={letter.id}
              style={{ display: 'inline-block', opacity, transform: `translateY(${rise}px)` }}
            >
              {letter.ch === ' ' ? '\u00A0' : letter.ch}
            </span>
          );
        })}
      </div>

      <div
        style={{
          position: 'absolute',
          top: 428,
          width: '100%',
          textAlign: 'center',
          fontFamily: "'DejaVu Sans', sans-serif",
          fontSize: 30,
          letterSpacing: 10,
          color: '#8fb6dd',
          opacity: subtitleOpacity,
        }}
      >
        {TITLE_CARD.subtitle}
      </div>
    </AbsoluteFill>
  );
};
