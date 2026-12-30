#!/usr/bin/env python3
"""Battery for fold_framework_cells.py --update-enrolled (governed
replace route). Builds scratch catalogues only; production is
never touched. Run: python3 tools/test_fold_framework_cells.py
Exit 0 = all cases pass."""
import importlib.util
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

TOOL = Path(__file__).with_name("fold_framework_cells.py")
spec = importlib.util.spec_from_file_location("fold", TOOL)
fold = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fold)

PROV = None  # written per-run
FAILURES = []


def make_cell(base, files):
    base = Path(base)
    base.mkdir(parents=True, exist_ok=True)
    for rel, content in files.items():
        p = base / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(content, encoding="utf-8")
    return base


def write_catalogue(root, entries):
    """entries: list of root-relative cell paths already on disk."""
    lines = ["# scratch catalogue\n", "cells:\n"]
    for path in entries:
        fr = fold.freeze_of_cell(Path(root) / path)
        lines += [f"  - path: {path}\n", "    ref: working-tree\n",
                  f"    freeze: {fr}\n", "    family: template\n"]
    (Path(root) / "catalogue.yml").write_text("".join(lines), encoding="utf-8")


def run_tool(root, *extra):
    return subprocess.run(
        [sys.executable, str(TOOL), "--root", str(root),
         "--provenance", str(PROV), *extra],
        capture_output=True, text=True)


def check(name, cond, detail=""):
    print(f"{'PASS' if cond else 'FAIL'} {name} {detail}")
    if not cond:
        FAILURES.append(name)


def census_ok(root):
    text = (Path(root) / "catalogue.yml").read_text(encoding="utf-8")
    _, blocks = fold.parse_manifest(text)
    return not fold.census_errors(root, blocks)


def build_scratch(tmp):
    root = Path(tmp) / "catalogue"
    alpha = "cells/lang/templates/alpha/app"
    beta = "cells/lang/templates/beta/app"
    held = "cells/rust/templates/egui/desktop-app"
    make_cell(root / alpha, {"wannier.yml": "name: alpha\n",
                             "README.md": "alpha v1\n"})
    make_cell(root / beta, {"wannier.yml": "name: beta\n",
                            "README.md": "beta v1\n"})
    make_cell(root / held, {"wannier.yml": "name: egui\n",
                            "README.md": "egui held v1\n"})
    make_cell(root / "cells/solo", {"wannier.yml": "name: solo\n"})
    write_catalogue(root, ["cells/lang", alpha, beta,
                           "cells/rust", held, "cells/solo"])
    return root, alpha, beta, held


def gen(tmp, name, files):
    return make_cell(Path(tmp) / "gen" / name, files)


def main():
    global PROV
    tmp = tempfile.mkdtemp(prefix="fold-update-test-")
    try:
        prov = Path(tmp) / "prov.json"
        prov.write_text('{"source_workflow": "test", "record": "test",'
                        ' "date": "2026-12-30"}', encoding="utf-8")
        PROV = prov

        # 1. Happy path: enrolled + allow-listed cell is replaced,
        #    its pin and its ancestor pin recomputed, backup taken.
        root, alpha, beta, held = build_scratch(Path(tmp) / "t1")
        g = gen(tmp, "alpha2", {"wannier.yml": "name: alpha\n",
                                "README.md": "alpha v2\n"})
        r = run_tool(root, "--update-enrolled", "--allow-update", alpha,
                     "--cell", f"{alpha}={g}",
                     "--backup-dir", str(Path(tmp) / "t1-backup"))
        check("happy exit 0", r.returncode == 0, r.stdout + r.stderr)
        check("happy content replaced",
              (root / alpha / "README.md").read_text() == "alpha v2\n")
        check("happy census verifies", census_ok(root))
        check("happy backup holds v1",
              (Path(tmp) / "t1-backup" / alpha / "README.md")
              .read_text() == "alpha v1\n")
        check("happy backup holds manifest",
              (Path(tmp) / "t1-backup" / "catalogue.yml").is_file())

        # 2. Refusal: cell not enrolled.
        root, alpha, beta, held = build_scratch(Path(tmp) / "t2")
        ghost = "cells/lang/templates/ghost/app"
        g = gen(tmp, "ghost", {"wannier.yml": "name: ghost\n"})
        before = (root / "catalogue.yml").read_bytes()
        r = run_tool(root, "--update-enrolled", "--allow-update", ghost,
                     "--cell", f"{ghost}={g}")
        check("non-enrolled refused", r.returncode != 0
              and "not currently enrolled" in r.stderr, r.stderr.strip())
        check("non-enrolled changed nothing",
              (root / "catalogue.yml").read_bytes() == before
              and not (root / ghost).exists())

        # 3. Refusal: held rust cell, even when allow-listed.
        root, alpha, beta, held = build_scratch(Path(tmp) / "t3")
        g = gen(tmp, "egui2", {"wannier.yml": "name: egui\n",
                               "README.md": "egui v2\n"})
        r = run_tool(root, "--update-enrolled", "--allow-update", held,
                     "--cell", f"{held}={g}")
        check("held refused", r.returncode != 0 and "held cell" in r.stderr,
              r.stderr.strip())
        check("held content unchanged",
              (root / held / "README.md").read_text() == "egui held v1\n")
        check("held census still verifies", census_ok(root))

        # 4. Refusal: enrolled cell not on the allow list.
        root, alpha, beta, held = build_scratch(Path(tmp) / "t4")
        g = gen(tmp, "alpha3", {"wannier.yml": "name: alpha\n",
                                "README.md": "alpha v3\n"})
        r = run_tool(root, "--update-enrolled", "--allow-update", beta,
                     "--cell", f"{alpha}={g}")
        check("unlisted refused", r.returncode == 1
              and "not on this run's --allow-update list" in r.stderr,
              r.stderr.strip())
        check("unlisted content unchanged",
              (root / alpha / "README.md").read_text() == "alpha v1\n")

        # 5. Rollback: second cell's generated tree carries a broken
        #    symlink, so its copy fails mid-run after the first cell
        #    was already replaced; everything must be restored.
        root, alpha, beta, held = build_scratch(Path(tmp) / "t5")
        ga = gen(tmp, "alpha-rb", {"wannier.yml": "name: alpha\n",
                                   "README.md": "alpha v2\n"})
        gb = gen(tmp, "beta-rb", {"wannier.yml": "name: beta\n",
                                  "README.md": "beta v2\n"})
        (gb / "broken-link").symlink_to("/nonexistent-target-xyz")
        before = (root / "catalogue.yml").read_bytes()
        r = run_tool(root, "--update-enrolled",
                     "--allow-update", alpha, "--allow-update", beta,
                     "--cell", f"{alpha}={ga}", "--cell", f"{beta}={gb}",
                     "--backup-dir", str(Path(tmp) / "t5-backup"))
        check("rollback exit 4", r.returncode == 4, r.stdout + r.stderr)
        check("rollback alpha restored",
              (root / alpha / "README.md").read_text() == "alpha v1\n")
        check("rollback beta restored",
              (root / beta / "README.md").read_text() == "beta v1\n")
        check("rollback manifest restored",
              (root / "catalogue.yml").read_bytes() == before)
        check("rollback census verifies", census_ok(root))
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    print("RESULT:", "ALL PASS" if not FAILURES else f"FAILURES {FAILURES}")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())
