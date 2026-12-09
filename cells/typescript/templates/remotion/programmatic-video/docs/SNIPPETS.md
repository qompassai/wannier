# Snippets — programmatic-video (Remotion)

Idiomatic fragments for the tasks the template's own hello-surface
touches, plus the next three things every project does next.
Each snippet is a file under `snippets/`; the same code appears
below in fenced blocks. **Gate: every snippet file typechecks
against the cell's pinned versions** (Remotion 4.0.549) with the
rendered project's toolchain — a snippet that does not compile
against the pin is a defect.

## Fade in (the hello-surface pattern) — `snippets/fade-in.tsx`

Interpolate-driven opacity + rise with clamped extrapolation — the motion primitive every composition starts from. Used by the payload's `TitleCard`.

```tsx
import {interpolate, useCurrentFrame} from 'remotion';

// The hello-surface pattern: a fade + rise driven entirely by
// interpolate(). Both extrapolations clamp, so the value is
// defined — and identical — at every frame, before and after
// the animation window.
export const FadeIn: React.FC<{children: React.ReactNode}> = ({children}) => {
  const frame = useCurrentFrame();

  const opacity = interpolate(frame, [0, 20], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });
  const translateY = interpolate(frame, [0, 20], [24, 0], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });

  return <div style={{opacity, transform: `translateY(${translateY}px)`}}>{children}</div>;
};
```

## Seeded particle field — `snippets/seeded-particles.tsx`

Deterministic randomness via `random(seed)`: a field that is identical on every render, every thread, every machine. Used by the payload's `TitleCard`.

```tsx
import {random, useCurrentFrame, useVideoConfig} from 'remotion';

// Seeded randomness: random(seed) returns the same value for
// the same seed on every thread and every machine, so a
// particle field is identical on every render. Math.random()
// would disagree with itself across the renderer's parallel
// tabs and is forbidden in Remotion projects. Per-item string
// seeds keep each particle independent of array order.
const PARTICLE_COUNT = 64;

export const SeededParticles: React.FC = () => {
  const frame = useCurrentFrame();
  const {width, height} = useVideoConfig();

  const particles = Array.from({length: PARTICLE_COUNT}, (_, i) => ({
    x: random(`particle-x-${i}`) * width,
    y: random(`particle-y-${i}`) * height,
    phase: random(`particle-phase-${i}`) * Math.PI * 2,
    radius: 1 + random(`particle-r-${i}`) * 2,
  }));

  return (
    <>
      {particles.map((particle, i) => {
        const opacity = 0.2 + 0.6 * (0.5 + 0.5 * Math.sin(frame * 0.08 + particle.phase));
        return (
          <div
            key={`${particle.x}:${particle.y}`}
            style={{
              position: 'absolute',
              left: particle.x,
              top: particle.y,
              width: particle.radius * 2,
              height: particle.radius * 2,
              borderRadius: '50%',
              backgroundColor: 'white',
              opacity,
            }}
          />
        );
      })}
    </>
  );
};
```

## Stitching scenes with Series — `snippets/sequence-timing.tsx`

The next thing every project does: multiple scenes on one timeline, timed by composition (including a negative-offset overlap window) instead of by editing scene internals.

```tsx
import {AbsoluteFill, Series} from 'remotion';

// Stitching scenes: <Series> plays its sequences back to
// back. A negative offset overlaps the previous scene (the
// window a transition animates inside); a positive offset
// inserts a gap. Each scene's useCurrentFrame() is relative
// to its own start, so scenes are authored independently
// and timed by composition, never by editing their insides.
const Scene: React.FC<{label: string; color: string}> = ({label, color}) => (
  <AbsoluteFill
    style={{
      backgroundColor: color,
      justifyContent: 'center',
      alignItems: 'center',
      fontSize: 64,
      color: 'white',
    }}
  >
    {label}
  </AbsoluteFill>
);

export const ThreeScenes: React.FC = () => {
  return (
    <Series>
      <Series.Sequence durationInFrames={45}>
        <Scene label="Intro" color="#0b3d66" />
      </Series.Sequence>
      <Series.Sequence durationInFrames={60} offset={-10}>
        <Scene label="Main" color="#14532d" />
      </Series.Sequence>
      <Series.Sequence durationInFrames={40}>
        <Scene label="Outro" color="#581c87" />
      </Series.Sequence>
    </Series>
  );
};
```

## Audio with a volume curve — `snippets/audio-volume-curve.tsx`

The second next thing: a score track from `public/`, extracted exactly at render time by `@remotion/media`, with volume authored as a function of the frame.

```tsx
import {Audio} from '@remotion/media';
import {interpolate, staticFile, useCurrentFrame} from 'remotion';

// Audio with a frame-authored volume curve. <Audio> from
// @remotion/media extracts the exact audio during rendering
// (via Mediabunny), so the track stays sample-synced to the
// timeline. The volume is a plain number computed from the
// frame with interpolate() — the old volume-callback form
// is deprecated. The file lives in public/ and is pinned
// with the repo: no remote audio, ever.
export const ScoredScene: React.FC = () => {
  const frame = useCurrentFrame();

  const volume = interpolate(frame, [0, 30, 120, 150], [0, 0.8, 0.8, 0], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });

  return <Audio src={staticFile('score.mp3')} volume={volume} />;
};
```

## Caption track (TikTok-style pages) — `snippets/captions-track.tsx`

The third next thing: word-by-word captions rendered from the `@remotion/captions` data IR — parse, page, highlight the active token.

```tsx
import type {Caption} from '@remotion/captions';
import {createTikTokStyleCaptions} from '@remotion/captions';
import {useCurrentFrame, useVideoConfig} from 'remotion';

// Word-by-word captions from the @remotion/captions IR.
// Captions are plain data — {text, startMs, endMs,
// timestampMs, confidence} — parsed from .srt/.vtt with
// parseSrt()/parseVtt() or produced by a transcription
// package, then paged by createTikTokStyleCaptions().
// Rendering is just a lookup: the page whose window
// contains the current time, with the active token lit.
export const CaptionTrack: React.FC<{captions: Caption[]}> = ({captions}) => {
  const frame = useCurrentFrame();
  const {fps} = useVideoConfig();
  const currentMs = (frame / fps) * 1000;

  const {pages} = createTikTokStyleCaptions({
    captions,
    combineTokensWithinMilliseconds: 1200,
  });
  const page = pages.find((p) => currentMs >= p.startMs && currentMs < p.startMs + p.durationMs);
  if (!page) {
    return null;
  }

  return (
    <div
      style={{
        position: 'absolute',
        bottom: 64,
        width: '100%',
        textAlign: 'center',
        fontSize: 44,
        fontWeight: 700,
        whiteSpace: 'pre',
      }}
    >
      {page.tokens.map((token, i) => (
        <span
          key={`${token.fromMs}:${token.text}`}
          style={{color: currentMs >= token.fromMs && currentMs < token.toMs ? '#ffd84d' : 'white'}}
        >
          {token.text}
        </span>
      ))}
    </div>
  );
};
```
