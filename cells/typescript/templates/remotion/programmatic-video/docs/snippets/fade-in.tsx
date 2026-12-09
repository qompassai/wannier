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
