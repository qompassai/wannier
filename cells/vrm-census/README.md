# vrm-census — folded tool cell

Folded into wannier on 2026-12-04 under the Owner's tooling build-out
(tranche T7 of `~/workspace/game-character-re-studies-20261204/TOOLING-MAP.md`).
The instrument is estate-authored: it was built by the Vesper Isles
character study lane from the VRM spec (derivation of record:
`vesper-isles/ADAPTATION.md` §3, tooling-gap finding; census questions
in that study's `CENSUS.md` §4/§8). Source of record:
`game-character-re-studies-20261204/vesper-isles/tools/vrm_census.py`,
sha256 `bc9d83c64b2f819c79a806e0734cc2c3220bc9b0aa8c919791dd61cfe582d5d9`
(a hash-verified copy is also staged in the primo seat
`~/.local/share/pax/game-character-re-20261204/vesper-isles/`).

The instrument lives under `template/` (`vrm_census.py` + its
`README.md`). The census logic is unchanged from the source of
record; the fold adds one named change — fail-closed GLB framing
validation: a truncated or corrupt GLB exits with a named
`vrm_census: error: ...` message and exit code 2, never a traceback
and never a silent partial census (the pre-fold instrument asserted
and raised on such input). Cell-local gate tests live under
`tests/` and are not part of the template payload.

## Gates (2026-12-04, primo)

Full numbers in `GATE-RESULTS.md`. Summary:

- **Cell test suite: 6 passed / 0 failed** (`tests/test_vrm_census.py`,
  stdlib unittest) — synthetic VRM 1.0 and 0.x fixtures read exactly
  (meshes, morphs, expression/group binds, skinning histogram with
  independently recomputed entropy), both spring-bone generations'
  parsers exercised on planted fixtures, and the adversarial planted
  controls (truncated GLB ×2, bad magic) fail closed as specified.
- **Estate-VRM gates: PASS** on the estate's own VRMs —
  `seraphine.vrm`, `seraphine_graded.vrm` (lumen factory assets) and
  `vivienne.vrm` (torogao proving seat). Skinning histograms sum to
  the sampled vertex counts; entropies are sane (5.8054 bits for
  Séraphine's uniform 4-influence weights; 3.9497 bits for Vivienne's
  1–2-influence distribution). Cross-check against lumen's
  `inspect_vrm` (lumen-factory): **full agreement** on flavor, node
  count, humanoid bone count, and expression names + bind counts for
  all three files. (Lumen's reader does not expose verts/faces/morph
  counts, so that overlap is not applicable; the census's own
  framing check — GLB bytes consumed == file size — held on all
  three.)
- **Spring bones — HELD paths now exercised, with a measured
  absence:** none of the three estate VRMs carries `VRMC_springBone`
  (1.0) or `secondaryAnimation` (0.x), so on estate subjects the
  spring paths execute and report absence; both generations' spring
  parsing is proven on the planted synthetic fixtures in the test
  suite. This closes the study's HELD-UNTESTED skinning/spring gates
  to the extent the existing subjects allow.

## Open gate (pending, not blocking)

- **Main8 reconciliation:** the census of Vesper Isles' `Main8.vrm`
  and its reconciliation against lumen's readers await
  re-acquisition of that file — it was deleted from primo before
  measurement (study `CENSUS.md` §8). Re-acquisition is an Owner
  act; the gate stays recorded here and in the study record until
  then.
