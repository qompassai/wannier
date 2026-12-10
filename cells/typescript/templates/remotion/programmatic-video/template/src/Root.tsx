import { Composition } from 'remotion';
import { TITLE_CARD, TitleCard } from './TitleCard';

export const RemotionRoot: React.FC = () => {
  return (
    <Composition
      id="TitleCard"
      component={TitleCard}
      durationInFrames={TITLE_CARD.durationInFrames}
      fps={TITLE_CARD.fps}
      width={TITLE_CARD.width}
      height={TITLE_CARD.height}
    />
  );
};
