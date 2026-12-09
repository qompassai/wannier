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
