# Remotion — TypeScript

- **Verdict:** CURRENT (2026-12-09) — with a licence caveat:
  Remotion is under its own custom licence (below), not an
  OSI licence. Technically current and actively maintained;
  adopt with the licence stated, never silently.
- **What it is:** A framework for creating videos
  programmatically in React. A composition is a React
  component plus metadata (width, height, fps,
  durationInFrames); rendering evaluates the component at
  each frame number in headless Chrome and encodes the
  frames (FFmpeg) to MP4 and other formats. Four render
  routes share the model: Studio (interactive preview),
  Player (in-page playback), CLI and the Node API
  (`@remotion/renderer`) for file rendering, and Lambda /
  Cloud Run for chunked cloud rendering.
- **Use-case fit:** The right tool when video is
  code-as-animation: frame-exact, deterministic,
  data-driven artefacts — title cards, slates, data films,
  kinetic type, captioned pieces, generated variants. The
  frame-purity model (seeded `random()`, frame-only clock,
  bundle-frozen assets) matches the estate's determinism
  bar (D-1397). Not the right tool for real-time interactive
  surfaces (use a runtime engine/UI), for hand-editing
  recorded footage (use an editor), or for per-frame
  generative synthesis (use the img2video pipeline).
- **Wannier cell:** `cells/typescript/templates/remotion/programmatic-video`
  in qompassai/wannier — strict TypeScript + React 19,
  exact lockstep pins (all Remotion packages 4.0.549),
  committed lockfile, gate-compiled snippets, and an
  end-to-end consumer proof (a brokered primo render whose
  frames are checked against the composition's parameters).
- **Licence:** the Remotion License (`LICENSE.md` in the
  repo). Free License covers individuals, for-profit
  organisations with up to 3 employees, and non-profits —
  commercial use for creating videos and images included;
  selling a derivative of Remotion itself is disallowed.
  Company License above the threshold (Creators $25/mo/seat;
  Automators $0.01/render, $100/mo minimum; Enterprise from
  $500/mo). No content restrictions. 5.0 will count
  contractors/founders toward headcount. The cell's docs
  pack (`docs/LINKS.md`) carries the full reading.
- **STACK-FIT:** no cell in STACK-FIT (the frameworks-research
  set carried no Remotion file; this entry is the fresh
  record).

## Maintenance evidence (checked 2026-12-09)

- Latest release: 4.0.549 (`v4.0.549`), 2026-12-07 —
  https://github.com/remotion-dev/remotion/releases and the
  npm registry (`npm view remotion version`, queried
  2026-12-09) agree; the docs' upgrading page names
  4.0.549 as current. Passes the 12-month release-recency
  check by a wide margin (patch cadence is near-daily).
- Default-branch activity: commit `63820cbc` on 2026-12-09
  — https://github.com/remotion-dev/remotion/commits —
  passes the 6-month activity check.
- Death flags: none found — repository not archived, no
  deprecated / EOL / unmaintained notice in the repo or
  docs (2026-12-09). Structural note: 5.0 is in preparation
  (migration guide and licence changes published); the cell
  pins 4.0.549 and treats the major upgrade as a deliberate,
  gated act.
- Governance: Remotion (Jonny Burger and team), a
  commercial open-core company —
  https://github.com/remotion-dev/remotion/graphs/contributors

## Links

- Official documentation: https://www.remotion.dev/docs
- Reference / API: https://www.remotion.dev/docs/api
- Repository: https://github.com/remotion-dev/remotion
- Changelog / releases: https://www.remotion.dev/changelog
- Licence: https://github.com/remotion-dev/remotion/blob/main/LICENSE.md
- Community / support: https://www.remotion.dev/discord
