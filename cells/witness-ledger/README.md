# witness-ledger — T-LE-2 Witness / Fact-Ledger Harness cell

Estate-authored SFW harness template (Harness Programme Phase 3,
2026-12-07), specified in
`~/workspace/harness-programme-20261207/TEMPLATE-SPEC.md` §5. Bloch
label: **sfw** (wannier is the SFW template home, TEMPLATE-SPEC §1).

The witness shape: a parser (`ledger_build`) reproduces corpus ground
truth mechanically before any model run; witness arms are scored
against that ledger. The template ships a working skeleton — parser,
arm definitions (including the mandatory negative-control arm), the
`run_witness` runner emitting `verdict-record/1`, a 4-document toy
corpus with 2 adversarial trap lines, and a hand-derived pinned
expected ledger — sufficient for Phase 4 to instantiate and validate
per the spec's §5 hook.

The payload lives under `template/`; its `HARNESS.md` carries the
`harness-id/1` identity header and the mandatory `record_coverage`
declaration (how negatives are externalised — the Manuscript A1
lesson). Cell-local gate tests live under `tests/` and are not part
of the template payload.
