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
