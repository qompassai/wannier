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
