# vrm_census.py — VRM/glTF census + image extraction

Stdlib-only Python 3. No dependencies, no network.

    python3 vrm_census.py <file.vrm> [--extract-dir DIR] [--out census.json]

Mechanical counts only: meshes/primitives, verts/faces, morph
targets, VRM blendshape groups (VRM 0.x `blendShapeMaster` and
VRM 1.0 `expressions`, with bind and material-bind counts), the
humanoid bone map, skins/joints, the skinning influence distribution
plus its Shannon entropy over rounded weight values, spring bones
(1.0 `VRMC_springBone` springs/colliders/collider groups; 0.x
`secondaryAnimation`), materials including MToon
(`VRMC_materials_mtoon` / 0.x `materialProperties` shader), and the
image inventory. With `--extract-dir`, embedded images are extracted
byte-identical (with their sha256 printed) and the glTF JSON is
written beside them; pixel decode is a separate step, not done here.

The report (stdout, or `--out`) carries the file's sha256 and
`glb_consumed_bytes` — the GLB framing check: consumed bytes must
equal the file size. A second reader (lumen's `vrm_inspect` /
`inspect_vrm`, or a Blender glTF import census) must agree on the
overlapping counts before any number is cited as PASS.

Fail-closed: a truncated or corrupt GLB, a non-GLB file, or a
malformed structure exits with `vrm_census: error: ...` on stderr
and exit code 2 — never a traceback, never a partial census.

Provenance: estate-authored for the Vesper Isles character study
(2026-12-04) from the VRM spec; folded into wannier as
`cells/vrm-census` the same day (see the cell README for gates and
the open Main8 reconciliation gate). Gate tests:
`../tests/test_vrm_census.py` in the cell.
