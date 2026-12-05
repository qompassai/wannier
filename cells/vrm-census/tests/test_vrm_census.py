#!/usr/bin/env python3
"""Gate tests for the vrm-census cell (stdlib unittest only).

Half validation, half adversarial:
- validation: synthetic VRM 1.0 GLB (springBone + expressions +
  skinning) and synthetic VRM 0.x GLB (blendShapeMaster +
  secondaryAnimation) read back with exact expected counts, and the
  skinning entropy recomputed independently in the test.
- adversarial (planted controls): a truncated GLB and a bad-magic
  file must fail closed — nonzero exit, a named `vrm_census: error:`
  line on stderr, no traceback, and no partial census on stdout.
- estate gate: when an estate VRM is present (default primo path or
  $VRM_CENSUS_ESTATE_VRM), its skinning histogram must sum to its
  sampled vertex count and its expression table must be non-empty.

Run: python3 -m unittest discover -s tests -v   (from the cell root)
"""
import json, math, os, struct, subprocess, sys, tempfile, unittest
from collections import Counter
from pathlib import Path

CELL = Path(__file__).resolve().parent.parent
TOOL = CELL / "template" / "vrm_census.py"


def build_glb(gltf, bin_bytes):
    js = json.dumps(gltf).encode()
    js += b" " * (-len(js) % 4)
    bin_bytes += b"\0" * (-len(bin_bytes) % 4)
    total = 12 + 8 + len(js) + 8 + len(bin_bytes)
    out = [b"glTF", struct.pack("<II", 2, total),
           struct.pack("<II", len(js), 0x4E4F534A), js,
           struct.pack("<II", len(bin_bytes), 0x004E4942), bin_bytes]
    return b"".join(out)


def skinned_fixture(extensions):
    """One quad: 4 verts, 2 faces, 1 morph target, known weights."""
    pos = struct.pack("<12f", 0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0)
    morph = struct.pack("<12f", 0, 0.1, 0, 0, 0.1, 0, 0, 0.1, 0, 0, 0.1, 0)
    joints = struct.pack("<16B", 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 2, 3, 0, 0, 0, 0)
    weights = struct.pack("<16f",
                           1, 0, 0, 0,
                           0.5, 0.5, 0, 0,
                           0.25, 0.25, 0.25, 0.25,
                           1, 0, 0, 0)
    idx = struct.pack("<6H", 0, 1, 2, 0, 2, 3)
    bin_bytes = pos + morph + joints + weights + idx
    views = []
    off = 0
    for n in (len(pos), len(morph), len(joints), len(weights), len(idx)):
        views.append({"buffer": 0, "byteOffset": off, "byteLength": n})
        off += n
    gltf = {
        "asset": {"version": "2.0"},
        "extensionsUsed": list(extensions),
        "extensions": extensions,
        "buffers": [{"byteLength": len(bin_bytes)}],
        "bufferViews": views,
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3"},
            {"bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3"},
            {"bufferView": 2, "componentType": 5121, "count": 4, "type": "VEC4"},
            {"bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC4"},
            {"bufferView": 4, "componentType": 5123, "count": 6, "type": "SCALAR"},
        ],
        "meshes": [{"name": "Quad", "primitives": [{
            "attributes": {"POSITION": 0, "JOINTS_0": 2, "WEIGHTS_0": 3},
            "indices": 4,
            "targets": [{"POSITION": 1}],
            "extras": {"targetNames": ["Smile"]}}]}],
        "nodes": [{"name": "Hips", "mesh": 0, "skin": 0}, {"name": "Spine"}],
        "skins": [{"name": "Skin", "joints": [0, 1], "skeleton": 0}],
        "materials": [{"name": "Mat"}],
        "images": [],
    }
    return build_glb(gltf, bin_bytes)


def v1_fixture():
    return skinned_fixture({
        "VRMC_vrm": {
            "specVersion": "1.0",
            "meta": {"name": "Synthetic", "authors": ["test"]},
            "humanoid": {"humanBones": {"hips": {"node": 0}, "spine": {"node": 1}}},
            "expressions": {"preset": {"happy": {"morphTargetBinds": [
                {"node": 0, "index": 0, "weight": 1.0}]}},
                            "custom": {}},
        },
        "VRMC_springBone": {
            "springs": [{"joints": [{"node": 1}, {"node": 0}], "colliderGroups": []}],
            "colliders": [{"node": 1, "shape": {"sphere": {"offset": [0, 0, 0], "radius": 0.1}}}],
            "colliderGroups": [{"name": "g", "colliders": [0]}],
        },
    })


def v0_fixture():
    return skinned_fixture({
        "VRM": {
            "exporterVersion": "test-0.x",
            "meta": {"title": "Synthetic0"},
            "humanoid": {"humanBones": [{"bone": "hips", "node": 0}]},
            "blendShapeMaster": {"blendShapeGroups": [
                {"name": "Joy", "presetName": "joy", "isBinary": False,
                 "binds": [{"mesh": 0, "index": 0, "weight": 100}],
                 "materialValues": []}]},
            "secondaryAnimation": {
                "boneGroups": [{"comment": "hair", "bones": [1],
                                "colliderGroups": [], "stiffiness": 0.5}],
                "colliderGroups": []},
            "materialProperties": [{"name": "Mat", "shader": "VRM/MToon",
                                    "floatProperties": {}, "vectorProperties": {}}],
        },
    })


def run_tool(path):
    return subprocess.run([sys.executable, str(TOOL), str(path)],
                          capture_output=True, text=True)


class CensusValidation(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, name, data):
        p = self.dir / name
        p.write_bytes(data)
        return p

    def check_skinning(self, r):
        self.assertEqual(r["total_verts"], 4)
        self.assertEqual(r["total_faces"], 2)
        prim = r["meshes"][0]["primitives"][0]
        self.assertEqual(len(prim["targets"]), 1)
        self.assertEqual(prim["extras_targetNames"], ["Smile"])
        self.assertEqual(r["glb_consumed_bytes"], r["bytes"])
        sk = r["skinning"]
        self.assertEqual(sk["verts_sampled"], 4)
        self.assertEqual(sk["influence_count_hist"], {"1": 2, "2": 1, "4": 1})
        # Independent entropy recomputation over the rounded weight values.
        vals = [1.0, 0.5, 0.5, 0.25, 0.25, 0.25, 0.25, 1.0]
        c = Counter(vals)
        expect = -sum((n / len(vals)) * math.log2(n / len(vals)) for n in c.values())
        self.assertAlmostEqual(sk["entropy_bits"], round(expect, 4), places=4)

    def test_v1_spring_and_expressions(self):
        p = self.write("synth1.vrm", v1_fixture())
        out = run_tool(p)
        self.assertEqual(out.returncode, 0, out.stderr)
        r = json.loads(out.stdout)
        self.check_skinning(r)
        self.assertEqual(r["vrm"]["specVersion"], "1.0")
        self.assertEqual(r["vrm"]["humanoid"], {"hips": {"node": 0}, "spine": {"node": 1}})
        self.assertEqual(r["vrm"]["expressions"]["happy"]["binds"], 1)
        sb = r["vrm"]["springBone"]
        self.assertEqual(len(sb["springs"]), 1)
        self.assertEqual(len(sb["springs"][0]["joints"]), 2)
        self.assertEqual(len(sb["colliders"]), 1)
        self.assertEqual(len(sb["colliderGroups"]), 1)

    def test_v0_groups_and_secondary_animation(self):
        p = self.write("synth0.vrm", v0_fixture())
        out = run_tool(p)
        self.assertEqual(out.returncode, 0, out.stderr)
        r = json.loads(out.stdout)
        self.check_skinning(r)
        groups = r["vrm"]["vrm0_blendShapeGroups"]
        self.assertEqual([(g["name"], g["presetName"], g["binds"]) for g in groups],
                         [("Joy", "joy", 1)])
        sa = r["vrm"]["vrm0_secondaryAnimation"]
        self.assertEqual(len(sa["boneGroups"]), 1)
        self.assertEqual(sa["boneGroups"][0]["bones"], [1])
        self.assertEqual(r["vrm"]["vrm0_materialProperties"][0]["shader"], "VRM/MToon")


class CensusAdversarial(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def check_fail_closed(self, name, data, needle):
        p = self.dir / name
        p.write_bytes(data)
        out = run_tool(p)
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("vrm_census: error:", out.stderr)
        self.assertIn(needle, out.stderr)
        self.assertNotIn("Traceback", out.stderr)
        self.assertEqual(out.stdout.strip(), "", "no partial census on stdout")

    def test_truncated_glb_fails_closed(self):
        data = v1_fixture()
        self.check_fail_closed("cut.vrm", data[: len(data) // 2], "truncated")

    def test_header_only_fails_closed(self):
        self.check_fail_closed("tiny.vrm", v1_fixture()[:8], "truncated")

    def test_bad_magic_fails_closed(self):
        data = b"XXXX" + v1_fixture()[4:]
        self.check_fail_closed("bad.vrm", data, "not a GLB")


ESTATE_VRM = os.environ.get(
    "VRM_CENSUS_ESTATE_VRM",
    str(Path.home() / ".GH/Qompass/lumen/crates/lumen-factory/assets/seraphine.vrm"))


@unittest.skipUnless(Path(ESTATE_VRM).exists(), "estate VRM not present on this host")
class CensusEstateGate(unittest.TestCase):
    def test_estate_vrm_skinning_and_expressions(self):
        out = run_tool(ESTATE_VRM)
        self.assertEqual(out.returncode, 0, out.stderr)
        r = json.loads(out.stdout)
        sk = r["skinning"]
        self.assertEqual(sum(sk["influence_count_hist"].values()), sk["verts_sampled"])
        self.assertEqual(sk["verts_sampled"], r["total_verts"])
        self.assertGreater(sk["entropy_bits"], 0)
        self.assertLess(sk["entropy_bits"], 8)
        self.assertTrue(r["vrm"]["expressions"])


if __name__ == "__main__":
    unittest.main()
