import { Config } from '@remotion/cli/config';

// Render settings of record for every project rendered from this
// cell. PNG frame capture (not the default JPEG) so frames are
// pixel-exact; yuv420p + h264 so output is phone-playable without
// a re-encode. Settings live in code, not in CLI flags, so a
// render is reproducible from the repo alone.
Config.setVideoImageFormat('png');
Config.setPixelFormat('yuv420p');
Config.setCodec('h264');
Config.setOverwriteOutput(true);
