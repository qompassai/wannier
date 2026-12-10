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
