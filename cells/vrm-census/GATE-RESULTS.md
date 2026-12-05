# vrm-census — gate results (2026-12-04, primo)

Verifier discipline: every claimed gate ships its positive control in
the same session; countable things are counted mechanically. The
second reader is lumen-factory's `inspect_vrm` (run via a temporary
probe test in the lumen mirror, deleted after the run; the lumen
tree was left untouched).

## Cell test suite — PASS (6/6)

`python3 -m unittest discover -s tests -v` from the cell root:

- `test_v1_spring_and_expressions` — synthetic VRM 1.0 GLB: verts 4,
  faces 2, 1 morph target (`Smile` via `extras.targetNames`),
  GLB consumed == file bytes, humanoid {hips, spine}, expression
  `happy` binds 1, springBone read exactly (1 spring, 2 joints,
  1 collider, 1 collider group). Skinning: sampled 4, influence
  histogram {1: 2, 2: 1, 4: 1}, entropy matches the test's
  independent recomputation.
- `test_v0_groups_and_secondary_animation` — synthetic VRM 0.x GLB:
  blendShape group `Joy`/`joy` binds 1, secondaryAnimation
  1 boneGroup (bones [1]), MToon materialProperties shader read.
- `test_truncated_glb_fails_closed`, `test_header_only_fails_closed`,
  `test_bad_magic_fails_closed` — planted controls: nonzero exit,
  `vrm_census: error: ...` naming the defect on stderr, no
  traceback, empty stdout (no partial census).
- `test_estate_vrm_skinning_and_expressions` — estate gate below
  (runs when the estate VRM is present; on primo it ran and passed).

## Estate-VRM runs (folded cell, `template/vrm_census.py`)

| Subject | Bytes | sha256 (head) | Verts | Faces | Nodes | Morphs | Skin joints |
|---|---|---|---|---|---|---|---|
| seraphine.vrm | 251,340 | ad2090e8461d | 1,370 | 2,618 | 67 | 28 (head prim) | 65 |
| seraphine_graded.vrm | 274,976 | b2f35aaf546f | 1,370 | 2,618 | 67 | 28 (head prim) | 65 |
| vivienne.vrm | 3,199,948 | 35a89fa20ec6 | 23,775 | 9,668 | 59 | 36 (body mesh) | 54 |

- GLB consumed bytes == file size on all three.
- Skinning: Séraphine (both files) sampled 1,370, histogram
  {4: 1,370}, entropy 5.8054 bits. Vivienne sampled 23,775,
  histogram {1: 14,151, 2: 9,624}, entropy 3.9497 bits. Histogram
  sums equal the sampled counts in every case.
- Expressions (all VRM 1.0): Séraphine 11 groups (5 preset + 6
  custom, 1 bind each), identical in source and graded files;
  Vivienne 18 groups (9 preset + 9 custom; bind counts 0–8,
  `neutral` binds 0).
- Image extraction executed on seraphine.vrm (`--extract-dir`):
  `image_00.png` (23,629 bytes, the `atlas` PNG) + `gltf.json`
  written.
- Spring bones: **no estate subject carries spring data** — no
  `VRMC_springBone`, no 0.x `secondaryAnimation` in any of the
  three files (measured absence; the paths execute and report
  none). Parser proof for both generations is the synthetic-fixture
  pair in the test suite.

## Cross-check vs lumen `inspect_vrm` — AGREEMENT

For all three files the two readers agree exactly on: flavor
(vrm-1.0), node count (67 / 67 / 59), humanoid bone count
(18 / 18 / 54), and every expression name with its bind count
(Séraphine preset angry/happy/neutral/sad/surprised + custom
annoyed/determined/embarrassed/fun/smug/worried, 1 bind each;
Vivienne preset aa/blink/blinkLeft/blinkRight/ee/ih/neutral(0)/oh/ou
+ custom arousal 6, bliss 6, desire 5, joy 4, longing 4,
overwhelmed 5, playful 4, smile 3, trance 8). No deltas.
Lumen's reader does not expose verts/faces/morph counts, so there
is no overlap to check on those fields.

## Open gate

Main8.vrm reconciliation — pending re-acquisition (Owner act);
see the cell README. NOT RUN, recorded as environmental, not waived.
