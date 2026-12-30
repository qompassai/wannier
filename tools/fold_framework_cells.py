#!/usr/bin/env python3
"""fold_framework_cells — wannier's framework-cell fold tool (Wave 7b).

The governed route for landing generated framework cells into the
production catalogue. A framework cell lives INSIDE its language
cell's tree (cells/<lang>/templates/<framework>/<use-case> under
cells/<lang>), so installing one changes the parent cell's live
freeze and plain `catalogue enrol` refuses (WNR-FREEZE census
rollback). This tool is the fold act the estate used historically:

  1. Preflight census: every enrolled entry in the standing
     manifest must verify against its pin before anything moves.
     A pre-existing mismatch refuses the whole fold untouched.
  2. Install each named generated cell into the tree. A cell
     whose address is already enrolled with DIFFERENT content
     is refused by name and never overwritten; a byte-identical
     already-enrolled cell is a no-op.
  3. Recompute the freeze of every enrolled ancestor of an
     installed cell (component-wise prefix, e.g. cells/go for
     cells/go/templates/fyne/desktop-app) exactly as
     src/catalogue.rs defines it, and re-pin those entries.
  4. Append manifest entries for the new cells (family template,
     provenance from the named provenance file, ref as enrol
     computes it: git HEAD of the root, else "working-tree").
  5. Whole-catalogue census over the rewritten manifest. Any
     failure restores the original manifest bytes and removes
     the installed cell trees (rollback), then refuses loudly.

The freeze law is not weakened: pins are recomputed from live
bytes, never copied from a document, and after a fold a tampered
cell still fails the census with WNR-FREEZE semantics (the tool's
own preflight and the wannier binary both refuse it).

Usage:
  fold_framework_cells.py --root CATALOGUE_ROOT \
      --provenance PROV.json \
      --cell cells/go/templates/fyne/desktop-app=GENERATED_DIR \
      [--cell ...] [--dry-run]

Exit codes: 0 clean fold (or no-op), 3 fold landed but one or
more cells were refused as already-enrolled-differing, 1 refusal
(nothing changed).
Requires Python 3 stdlib only.
"""

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path


# ------------------------------------------------------------ freeze
# Exactly src/catalogue.rs: walk the cell dir (skip .git dirs),
# symlinks pin "link:" + target bytes, regular files pin their
# content sha256; freeze = sha256 over entries sorted by raw
# relative path bytes of (path_bytes \0 sha256hex \n).

def cell_files(cell_dir):
    cell_dir = Path(cell_dir)
    recs = []
    for dirpath, dirnames, filenames in os.walk(cell_dir):
        dirnames[:] = sorted(d for d in dirnames if d != ".git")
        names = list(filenames)
        # os.walk puts symlinks-to-dirs in dirnames; catalogue.rs
        # treats any non-dir symlink as a file rec. Move them over.
        for d in list(dirnames):
            p = Path(dirpath) / d
            if p.is_symlink():
                dirnames.remove(d)
                names.append(d)
        for name in sorted(names):
            p = Path(dirpath) / name
            rel = p.relative_to(cell_dir).as_posix()
            rel_bytes = os.fsencode(rel)
            if p.is_symlink():
                target = os.fsencode(os.readlink(p))
                sha = hashlib.sha256(b"link:" + target).hexdigest()
            elif p.is_file():
                sha = hashlib.sha256(p.read_bytes()).hexdigest()
            else:
                raise SystemExit(f"fold: cell contains a non-regular file: {p}")
            recs.append((rel_bytes, sha))
    recs.sort(key=lambda r: r[0])
    return recs


def freeze_of_cell(cell_dir):
    acc = b""
    for rel_bytes, sha in cell_files(cell_dir):
        acc += rel_bytes + b"\0" + sha.encode("ascii") + b"\n"
    return hashlib.sha256(acc).hexdigest()


# ------------------------------------------------------------ manifest
# Line-based, like catalogue.rs::rewrite_manifest: blocks start
# at "  - path: "; every other byte is preserved.

def parse_manifest(text):
    lines = text.splitlines(keepends=True)
    blocks = []  # (start_idx, end_idx, path, freeze, status)
    starts = [i for i, l in enumerate(lines) if l.startswith("  - path: ")]
    for n, s in enumerate(starts):
        e = starts[n + 1] if n + 1 < len(starts) else len(lines)
        path = lines[s][len("  - path: "):].strip()
        freeze = status = None
        for l in lines[s:e]:
            ls = l.strip()
            if ls.startswith("freeze:"):
                freeze = ls.split(":", 1)[1].strip()
            elif ls.startswith("status:"):
                status = ls.split(":", 1)[1].strip()
        blocks.append({"start": s, "end": e, "path": path,
                       "freeze": freeze, "status": status or "enrolled"})
    return lines, blocks


def yaml_scalar(s):
    plain = (s and all(c.isalnum() or c in "._/@:+- " for c in s)
             and not s.startswith(" ") and not s.endswith(" "))
    return s if plain else "'" + s.replace("'", "''") + "'"


def render_block(path, ref, freeze, provenance):
    out = [f"  - path: {path}\n", f"    ref: {ref}\n",
           f"    freeze: {freeze}\n", "    family: template\n",
           "    provenance:\n"]
    for k in sorted(provenance):
        out.append(f"      {k}: {yaml_scalar(str(provenance[k]))}\n")
    return "".join(out)


def census(root, lines, blocks):
    """Return (count, error) — every enrolled entry's live freeze
    recomputed against its pin."""
    n = 0
    for b in blocks:
        if b["status"] != "enrolled":
            continue
        n += 1
        cell_dir = Path(root) / b["path"]
        if not cell_dir.is_dir():
            return n, f"census: entry `{b['path']}` is missing from the tree"
        live = freeze_of_cell(cell_dir)
        if live != b["freeze"]:
            return n, (f"WNR-FREEZE: census: entry `{b['path']}` freezes to "
                       f"{live}, manifest pins {b['freeze']}")
    return n, None


def main():
    ap = argparse.ArgumentParser(description="Fold generated framework cells into a wannier catalogue.")
    ap.add_argument("--root", required=True)
    ap.add_argument("--provenance", required=True)
    ap.add_argument("--cell", action="append", default=[],
                    help="ADDRESS=GENERATED_DIR (repeatable)")
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    root = Path(args.root)
    manifest_path = root / "catalogue.yml"
    if not manifest_path.is_file():
        print(f"fold: no catalogue.yml at {manifest_path}", file=sys.stderr)
        return 1
    provenance = json.loads(Path(args.provenance).read_text(encoding="utf-8"))
    for field in ("source_workflow", "record", "date"):
        if not str(provenance.get(field, "")).strip():
            print(f"fold: provenance field `{field}` missing or empty", file=sys.stderr)
            return 1
    cells = []
    for spec in args.cell:
        addr, _, src = spec.partition("=")
        if not addr.startswith("cells/") or ".." in addr.split("/") or not src:
            print(f"fold: bad --cell `{spec}` (want cells/<...> = DIR)", file=sys.stderr)
            return 1
        if not (Path(src) / "wannier.yml").is_file():
            print(f"fold: generated cell {src} has no wannier.yml", file=sys.stderr)
            return 1
        cells.append((addr, Path(src)))
    if not cells:
        print("fold: no --cell named", file=sys.stderr)
        return 1

    original = manifest_path.read_bytes()
    text = original.decode("utf-8")
    lines, blocks = parse_manifest(text)
    by_path = {b["path"]: b for b in blocks}

    # 1. Preflight census — refuse on any mismatch we did not produce.
    count_before, err = census(root, lines, blocks)
    if err:
        print(f"fold: PREFLIGHT REFUSAL — standing catalogue does not verify: {err}",
              file=sys.stderr)
        return 1
    print(f"preflight census: {count_before} entries, all pins verify")

    # 2. Classify.
    installs, refused = [], []
    for addr, src in cells:
        src_freeze = freeze_of_cell(src)
        dest = root / addr
        if addr in by_path and by_path[addr]["status"] == "enrolled":
            if dest.is_dir() and freeze_of_cell(dest) == src_freeze \
                    and by_path[addr]["freeze"] == src_freeze:
                print(f"NO-OP {addr}: already enrolled, byte-identical")
            else:
                refused.append(addr)
                print(f"REFUSED {addr}: already enrolled with different content "
                      f"(pin {by_path[addr]['freeze']}, generated {src_freeze}) — "
                      "never overwritten by a fold", file=sys.stderr)
            continue
        if dest.exists():
            refused.append(addr)
            print(f"REFUSED {addr}: tree path already exists but is not enrolled — "
                  "a fold does not adopt standing tree content", file=sys.stderr)
            continue
        installs.append((addr, src, src_freeze))
    if not installs:
        print("fold: nothing to install")
        return 3 if refused else 0

    return finish(root, manifest_path, original, text, lines, blocks, by_path,
                  installs, refused, provenance, count_before, args.dry_run)


def finish(root, manifest_path, original, text, lines, blocks, by_path,
           installs, refused, provenance, count_before, dry_run):
    # Affected ancestors: enrolled entries that are a component-wise
    # proper prefix of an installed address.
    ancestors = []
    for b in blocks:
        if b["status"] != "enrolled":
            continue
        parts = b["path"].split("/")
        if any(addr.split("/")[:len(parts)] == parts and addr != b["path"]
               for addr, _, _ in installs):
            ancestors.append(b["path"])
    ancestors.sort()

    if dry_run:
        for addr, _, f in installs:
            print(f"PLAN FOLD {addr} freeze {f}")
        for a in ancestors:
            print(f"PLAN REPIN {a} (freeze recomputed after install)")
        return 3 if refused else 0

    # 3. Install.
    installed_dirs = []
    try:
        for addr, src, _ in installs:
            dest = Path(root) / addr
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copytree(src, dest)
            installed_dirs.append(dest)
            print(f"FOLD {addr} freeze {freeze_of_cell(dest)}")

        # 4. Recompute ancestor pins from live bytes.
        repins = {}
        for a in ancestors:
            new_freeze = freeze_of_cell(Path(root) / a)
            if new_freeze != by_path[a]["freeze"]:
                repins[a] = (by_path[a]["freeze"], new_freeze)
                print(f"REPIN {a}: {by_path[a]['freeze']} -> {new_freeze}")

        # 5. Rewrite manifest: replace freeze lines of repinned
        # ancestors in place; append new entry blocks.
        git_ref = subprocess.run(
            ["git", "-C", str(root), "rev-parse", "HEAD"],
            capture_output=True, text=True)
        ref = git_ref.stdout.strip() if git_ref.returncode == 0 \
            and git_ref.stdout.strip() else "working-tree"
        out_lines = list(lines)
        for b in blocks:
            if b["path"] in repins:
                for i in range(b["start"], b["end"]):
                    if out_lines[i].strip().startswith("freeze:"):
                        indent = out_lines[i][:len(out_lines[i]) - len(out_lines[i].lstrip())]
                        out_lines[i] = f"{indent}freeze: {repins[b['path']][1]}\n"
                        break
        new_text = "".join(out_lines)
        if not new_text.endswith("\n"):
            new_text += "\n"
        for addr, _, f in installs:
            new_text += render_block(addr, ref, f, provenance)
        manifest_path.write_text(new_text, encoding="utf-8")

        # 6. Whole-catalogue census; rollback on any failure.
        lines2, blocks2 = parse_manifest(new_text)
        count_after, err = census(root, lines2, blocks2)
        if err:
            manifest_path.write_bytes(original)
            for d in installed_dirs:
                shutil.rmtree(d)
            print(f"fold: CENSUS REFUSAL — rolled back: {err}", file=sys.stderr)
            return 1
        print(f"census: {count_before} -> {count_after} entries, all pins verify")
    except Exception as e:  # rollback on any mid-fold failure
        manifest_path.write_bytes(original)
        for d in installed_dirs:
            if d.exists():
                shutil.rmtree(d)
        print(f"fold: FAILURE — rolled back: {e}", file=sys.stderr)
        return 1
    return 3 if refused else 0


if __name__ == "__main__":
    sys.exit(main())
