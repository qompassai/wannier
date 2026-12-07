# T-MQ-3 — SFW Media Preset Pack (wannier instantiation)

```json
{
  "schema": "harness-id/1",
  "harness_name": "sfw-media-presets",
  "harness_version": "0.1.0",
  "harness_commit": "unpinned-template-instance",
  "template": { "name": "T-MQ-3", "spec_version": "1" },
  "suite": { "id": "sfw-media-preset-pack", "config": "presets.json + check-selection.json", "split": "n/a (configuration pack)", "revision": "media-qa-gate-presets-2026-12-02" },
  "scorer": { "name": "media-qa gate (T-MQ-1 instantiation)", "version": "estate media-QA gate, local-media-qa-gate skill", "normaliser": null },
  "judge_ref": null,
  "environment": {
    "image_digest": null,
    "hardware": "any (configuration data; measurement runs on the consuming gate's host)",
    "os": "any",
    "preconditions_checked": ["presets.json parses", "check-selection.json parses", "every preset names a control file"]
  },
  "bloch_label": "sfw",
  "cadence": "per-deliverable"
}
```

(`image_digest` is null because this pack is structured data with no
runtime image; the reason is stated here per TEMPLATE-SPEC §3. The
scorer's `normaliser` is null because this pack scores no text — the
consuming gate measures artefact bytes; GUIDE R19's normaliser rule
binds text-scored suites.)

## What this is

Named presets + check configuration for SFW deliverables — podcast,
trailer, festival audio, and the SFW SFX library class — consumed by
a T-MQ-1 artefact measurement gate (TEMPLATE-SPEC §8). Structured
data only; the pack contains no runner and no scorer.

**Source of record:** the estate media-QA gate
(`~/workspace/custom-skills/local-media-qa-gate/`). Every value in
`presets.json` is copied from the gate's `scripts/media_qa.py`
`PRESETS` table and `references/CHECKS.md` (including the estate
`sfx` preset, 2026-12-02). If the gate's values change, this pack
changes with them; the pack never originates a threshold.

## Files

- `presets.json` — per deliverable class: loudness / true-peak /
  loudness-range targets, dead-air limit, and format constraints,
  each class naming the media-QA preset it maps to.
- `check-selection.json` — per class: which of the gate's 19 checks
  apply, a SKIP rationale for every excluded check, and the named
  control file that exercises the preset.

## Controls

None of its own (TEMPLATE-SPEC §8): controls come from T-MQ-1's
generator run under these presets. `check-selection.json` names, for
each preset, the control file that exercises it (the estate
generator's outputs: `clean.mp4`, `clean-audio.wav`,
`defect-audioformat.wav`, …).

## Named verifier

Phase 4 validation (TEMPLATE-SPEC §8 hook), executed by the Phase 4
lane: run T-MQ-1 + this pack on the generated controls — the clean
control passes under every preset in the pack; a wrong-sample-rate
control trips `audio_format` under the spoken-word preset.
