# sfw-media-presets — T-MQ-3 SFW Media Preset Pack cell

Estate-authored SFW harness template (Harness Programme Phase 3,
2026-12-07), specified in
`~/workspace/harness-programme-20261207/TEMPLATE-SPEC.md` §8. Bloch
label: **sfw** (wannier is the SFW template home, TEMPLATE-SPEC §1).

Structured data only, consumed by a T-MQ-1 artefact measurement
gate: `presets.json` (per deliverable class — spoken-word, trailer,
festival-audio, sfx-library — loudness/true-peak/range targets and
format constraints) and `check-selection.json` (which of the gate's
19 checks apply per class, SKIP rationale per excluded check, and
the named control file exercising each preset). All values are the
estate media-QA gate's own (`local-media-qa-gate` skill: `PRESETS`
in `scripts/media_qa.py`, thresholds in `references/CHECKS.md`) —
the gate is the source of record; this pack originates nothing.

The payload lives under `template/`; its `HARNESS.md` carries the
`harness-id/1` identity header. Cell-local gate tests live under
`tests/` and are not part of the template payload.
