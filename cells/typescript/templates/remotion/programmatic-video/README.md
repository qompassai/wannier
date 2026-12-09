# programmatic-video — TypeScript × Remotion framework template

A wannier cell that renders a deterministic, code-authored
video project: strict TypeScript, React 19, exact lockstep
Remotion pins, a committed lockfile, and a real first
composition — `TitleCard`, a kinetic title card whose every
frame is a pure function of its frame number. This is the
estate's code-as-animation principle (D-1397) in video form:
motion is authored as exact, inspectable code and rendered
frame-exactly, the same frames on every run.

- **Taxonomy:** language `typescript` · framework `remotion` ·
  use-case `programmatic-video` (PLAN vocabulary: `video`-class,
  generated media surface).
- **Render address:**
  `wannier copy <wannier-repo>//cells/typescript/templates/remotion/programmatic-video <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (npm registry, checked 2026-12-09):** `remotion`,
  `@remotion/cli`, `@remotion/renderer`, `@remotion/media`,
  `@remotion/captions` — all **4.0.549** (Remotion's lockstep
  law: every Remotion package at the same exact version, no
  `^`); `react` / `react-dom` 19.3.1, `@types/react` 19.3.3,
  `@types/react-dom` 19.3.0, `typescript` 7.0.2,
  `@biomejs/biome` 2.6.10. Node >= 22.

> **Framework licence — read before use.** Remotion is under
> the **Remotion License**, a custom source-available licence
> (not OSI): free for individuals and organisations with up
> to 3 people, commercial use included; a Company License
> is required above that, and reselling a derivative of
> Remotion itself is disallowed. The rendered project's own
> code carries its own licence (`license_kind`) — the two
> instruments are separate. Full terms and the estate's
> reading: `docs/LINKS.md` and the programme ingestion
> record (`REMOTION-INGESTION.md`).

## Decision tree — is Remotion the right tool here?

Work the branches in order; each condition is checkable before
you write code.

1. **The deliverable must respond to a viewer in real time** —
   a game, an interactive page, a live dashboard. Check: if
   pausing, seeking and branching are user-driven at runtime,
   this is a runtime surface, not a rendered artefact.
   → **A runtime engine/UI cell** (Slint, Three.js); at most,
   embed a composition with `@remotion/player` for playback
   of a fixed timeline inside the page.
2. **The primary act is hand-editing footage on a timeline** —
   cutting recorded media by eye, editorial judgement per
   clip. Check: is the source material recorded video whose
   edit decisions are made by watching it? → **An editor-class
   tool** (the estate's Superpose line). Remotion authors
   motion in code; it is not an NLE.
3. **Each frame needs generative AI synthesis** — diffusion
   image/video models in the loop. Check: are frames produced
   by a model rather than computed? → **The img2video
   pipeline**; Remotion can still composite and caption the
   result downstream.
4. **Render volume is massive or bursty and AWS is
   acceptable** — thousands of renders, minute-scale
   deadlines. Check: does local/CI rendering miss the
   deadline at the required volume? → **The same
   compositions on `@remotion/lambda`** (chunked cloud
   rendering; note the Automators licence tier applies to
   rendering for customers). The compositions this cell
   authors are the input — nothing is re-authored.
5. **The video must be frame-exact, data-driven, and
   reproducible** — title cards, slates, data films, kinetic
   type, generated variants from structured input, where the
   same code + data must yield the same frames on any
   machine. Check: can every visual value be computed from
   the frame number and the input data? → **Remotion — this
   cell.**

**Recommendation:** for estate code-as-animation video
artefacts (title cards, generated media, captioned pieces),
Remotion via this cell is the default. Escalate to branches
1–4 only when their checkable condition is actually met.

## Gates (evidence of record, 2026-12-09)

1. Renders via `wannier copy` with `--defaults` and with a
   named `--data` set; `wannier verify` on a render exits 0.
2. In the render: `npm ci` from the committed lockfile,
   `npm run typecheck`, `npm run lint`, `npm run build` —
   all green; `npx remotion versions` reports one version.
3. Consumer proof: the rendered project's `TitleCard` is
   rendered to MP4 on primo under the broker; the output is
   h264 / yuv420p / +faststart, and extracted frames match
   the composition's parameters at the checked frames
   (pulse position and opacity windows are exact arithmetic
   in `src/TitleCard.tsx`).
4. Snippet gate: every `docs/snippets/` file typechecks
   against the pin with the rendered project's toolchain.
5. Template standard: payload README carries the Variant B
   header kit; the rendered LICENSE passes the checksum
   gate for the chosen `license_kind` (Apache-2.0 canonical
   text modulo the appendix copyright line).

## Publish cues

Dry-run only (wannier never publishes): `npm publish --dry-run`
(the rendered package is `private` until a publisher removes
it). Rendering and distributing videos made *with* the
project is governed by the Remotion License note above, not
by npm publication.

## Docs pack

- `docs/ARCHITECTURE.md` — project structure and the
  frame-to-MP4 path (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` — gate-compiled
  fragments: the hello-surface patterns plus sequencing,
  audio, and captions.
- `docs/LINKS.md` — official-first links, the licence of
  record, and dated currency evidence.
