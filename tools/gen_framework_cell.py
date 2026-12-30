#!/usr/bin/env python3
"""gen_framework_cell — wannier's framework-template generator.

Reads a framework-template SPEC (programme data:
framework-app-skills-20261230/work/framework-specs/<skill>.md)
and produces wannier's native template cell for it:

  cells/<lang>/templates/<framework>/<use-case>/
    wannier.yml      generated from the spec's parameters
    README.md        generated from the spec (identity, platforms,
                     scaffold + gate commands, spec SHA-256)
    template/<...>   the spec's file blocks, verbatim; layout-only
                     paths become named stub files (see below)

plus the wannier-cell/1 enrolment document for that cell (file
manifest + freeze, computed exactly as src/catalogue.rs defines
it: SHA-256 over sorted `path \\0 sha256` lines).

SPEC FORMAT (tolerant reader — the authoring waves write three
dialects; all are consumed, unknown shapes degrade to defaults
and are reported on stdout, never silently invented):
  identity   `framework:` / `language:` / `docs_version:` /
             `app_kind:` lines, in a preamble or an identity
             section; or a `## Cell` section naming lang /
             framework / use_case / version / title / summary.
  parameters a bullets-or-table section named parameters /
             template parameters / answers (bullet forms:
             `name` (type, default X, required), name: text,
             table rows | name | yes/no | meaning |).
  files      `## file: <path>` sections; fenced blocks whose
             info string carries `path=<path>`; `### <path>`
             blocks under a `## Files` section.
  layout     a fenced tree under layout / scaffold tree —
             paths with no file block become stub files whose
             single line names the spec and the scaffold
             command (comment syntax by extension; .json gets
             an empty object). {{param}} and <param> in stub
             paths are bound to the parameters' defaults.
  platforms  platform_build_config / per-platform build
             config / platform_config / platforms sections.
  scaffold   scaffold_commands / scaffold command / scaffold.
  gate       gate_commands / gate.

Cell identity comes from the spec's filename
(dev-<lang>-<framework>-build-<kind>.md), the one name every
dialect shares. Kind maps: webapps -> web-app, tui-apps ->
tui-app, apps -> desktop-app. Parameters the spec marks
required but gives no default receive a scaffoldable default
by name heuristic (name-like -> <framework>-app, identifier-
like -> com.example.<framework>app, enum -> first choice,
anything else -> the framework slug); the README lists every
parameter and its default so the choice is visible.

Determinism: same spec + provenance in, byte-identical cell
and document out. No timestamps, no host data. A changed spec
changes the cell (README carries the spec SHA-256); bump the
cell version in the spec's ## Cell section (or accept the
default 1 and let the enrolment record carry the change) when
a docs refresh rewrites a spec for an enrolled cell —
re-enrolment of a changed cell is a governed act, not this
script's.

Usage:
  gen_framework_cell.py SPEC --provenance PROV.json --out DIR \
      --document DOC.json [--catalogue-root ROOT] [--install]
  gen_framework_cell.py SPEC --provenance PROV.json --check CELLDIR

Enrolment is wannier's governed act, never this script's:
  wannier catalogue --root ROOT enrol --document DOC.json \
      --content-label sfw --provenance PROV.json

Requires Python 3 + PyYAML (present on primo). Qompass tree
only: this generator knows nothing of any other catalogue.
"""

import argparse
import hashlib
import json
import re
import shutil
import sys
import tempfile
from pathlib import Path

import yaml

# ------------------------------------------------------------ spec read


def split_sections(text):
    """[(level, title, body)] for ## / ### headings, in order."""
    out, current = [], None
    for line in text.splitlines():
        m = re.match(r"^(#{2,3})\s+(.*)$", line)
        if m:
            current = (len(m.group(1)), m.group(2).strip(), [])
            out.append(current)
        elif current is not None:
            current[2].append(line)
    return [(lvl, title, "\n".join(body)) for lvl, title, body in out]


def norm(title):
    return re.sub(r"[^a-z0-9]+", "_", title.lower()).strip("_")


def fenced_blocks(body):
    """[(info, content)] for every fenced block in body."""
    blocks, lines, i = [], body.splitlines(), 0
    while i < len(lines):
        if lines[i].startswith("```"):
            info = lines[i][3:].strip()
            buf = []
            i += 1
            while i < len(lines) and not lines[i].startswith("```"):
                buf.append(lines[i])
                i += 1
            blocks.append((info, "\n".join(buf) + "\n"))
        i += 1
    return blocks


def kv_lines(text):
    """key: value pairs from bullets or bare lines, anywhere."""
    out = {}
    for line in text.splitlines():
        m = re.match(r"^\s*(?:-\s*)?`?([a-z_]+)`?\s*:\s*(.+)$", line.strip())
        if m:
            out.setdefault(m.group(1), m.group(2).strip().strip("`"))
    return out


def skill_identity(spec_path):
    stem = Path(spec_path).stem
    kind = "desktop-app"
    for suffix, use_case in (("-build-webapps", "web-app"), ("-build-tui-apps", "tui-app"),
                             ("-build-apps", "desktop-app"), ("-packaging", "support")):
        if stem.endswith(suffix):
            kind = use_case
            stem = stem[: -len(suffix)]
            break
    parts = stem.split("-")
    if parts and parts[0] == "dev":
        parts = parts[1:]
    lang = parts[0] if parts else "unknown"
    framework = "-".join(parts[1:]) if len(parts) > 1 else lang
    return lang, framework, kind


# ------------------------------------------------------------ parameters

KNOWN_TYPES = {"string": "str", "str": "str", "int": "int", "integer": "int",
               "bool": "bool", "boolean": "bool", "float": "float",
               "enum": "str", "json": "json", "yaml": "yaml"}


def default_for(name, framework, choices):
    if choices:
        return choices[0]
    low = name.lower()
    if low == "resource_name":
        return "items"
    if "identifier" in low or low in ("app_id", "appid"):
        return f"com.example.{framework.replace('-', '')}app"
    if "name" in low:
        return f"{framework}-app"
    return framework


def parse_parameters(body, framework):
    params = []
    header = None
    for line in body.splitlines():
        line = line.strip()
        name = None
        fields = {}
        if line.startswith("|") and "---" not in line:
            cells = [c.strip().strip("`") for c in line.strip("|").split("|")]
            low = [c.lower() for c in cells]
            if any(h in low for h in ("name", "parameter")):
                header = low
                continue
            if not cells or not cells[0]:
                continue
            name = cells[0]
            col = {h: i for i, h in enumerate(header)} if header else {}
            def cell_of(*names, idx=None):
                for n in names:
                    if n in col and col[n] < len(cells):
                        return cells[col[n]]
                if header:
                    return ""
                return cells[idx] if idx is not None and idx < len(cells) else ""
            req = cell_of("required", idx=1)
            fields["required"] = req.lower() in ("yes", "true", "required") \
                or "required" in cell_of("default", idx=2)
            help_text = cell_of("meaning", "description", idx=1 if header else 2)
            if help_text and help_text != req:
                fields["help"] = help_text
            dflt = cell_of("default", idx=2 if header else None)
            if dflt and dflt not in ("—", "-", "") and "required" not in dflt:
                fields["default"] = dflt.strip("`")
        elif line.startswith("- "):
            m = re.match(r"^-\s+`?([A-Za-z_][A-Za-z0-9_]*)`?\s*(.*)$", line)
            if not m:
                continue
            name, rest = m.group(1), m.group(2)
            if rest.startswith(","):
                # multi-name bullet: a, b, c — one parameter each
                names = [name] + [p.strip().strip("`") for p in rest[1:].split(",")]
                names = [n.split(" ")[0] for n in names if n.strip()]
                for n in names:
                    if re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", n):
                        params.append((n, {"type": "str"}))
                continue
            fields["required"] = "required" in rest and "not required" not in rest
            dm = re.search(r"default[:\s]+`?([^`',\)]+)`?", rest)
            if dm:
                fields["default"] = dm.group(1).strip()
            em = re.search(r"enum:\s*([a-z0-9_\|\- ]+)", rest)
            if em:
                fields["choices"] = [c.strip() for c in em.group(1).split("|") if c.strip()]
            pm = re.search(r"\(([^)]*)\)", rest)
            if pm:
                for tok in pm.group(1).split(","):
                    tok = tok.strip()
                    if tok in KNOWN_TYPES:
                        fields["type"] = KNOWN_TYPES[tok]
                    elif tok.startswith("default"):
                        fields.setdefault("default", tok[len("default"):].strip(" `"))
            tail = rest.split("—", 1)[-1].strip() if "—" in rest else ""
            if tail and tail != rest:
                fields["help"] = tail
            elif ":" in rest and not pm:
                fields.setdefault("help", rest.split(":", 1)[1].strip())
            bm = re.search(r":\s*\[([^\]]*)\]\s*$", rest)
            if bm:
                fields["type"] = "json"
                fields["default"] = "[" + bm.group(1) + "]"
        if name:
            fields.setdefault("type", "str")
            params.append((name, fields))
    # Fill missing defaults, then bind defaults that reference
    # other parameters ({{Other}} / <Other>) to their defaults.
    filled = {}
    for name, f in params:
        filled[name] = f.get("default") or default_for(name, framework, f.get("choices"))
    for _ in range(3):
        for name in filled:
            d = filled[name]
            d = re.sub(r"\{\{(\w+)\}\}", lambda m: filled.get(m.group(1), m.group(1)), d)
            d = re.sub(r"<(\w+)>", lambda m: filled.get(m.group(1), m.group(1)), d)
            filled[name] = d
    for name, f in params:
        f["default"] = filled[name]
    return params


# ------------------------------------------------------------ files

STUB_COMMENT = {".py": "#", ".toml": "#", ".yaml": "#", ".yml": "#", ".sh": "#",
                ".bash": "#", ".rs": "//", ".go": "//", ".c": "//", ".h": "//",
                ".cpp": "//", ".js": "//", ".ts": "//", ".tsx": "//", ".jsx": "//",
                ".ini": ";", ".txt": "#", ".md": ""}


def stub_content(path, skill, scaffold_first):
    route = f"the scaffold route: {scaffold_first}" if scaffold_first else \
        "the scaffold route named in the spec"
    note = (f"Stub from the layout of framework-template spec {skill}; "
            f"real content comes from {route}")
    suffix = Path(path).suffix.lower()
    if suffix == ".json":
        return "{}\n"
    if suffix in (".xml", ".html"):
        return f"<!-- {note} -->\n"
    mark = STUB_COMMENT.get(suffix, "#")
    return f"{mark} {note}\n" if mark else note + "\n"


def layout_paths(body, defaults):
    """Rebuild relative paths from an indented layout tree.

    Depth is carried by indentation (tree glyphs stripped); a
    trailing-/ entry is a directory on the path stack, anything
    else is a file under the current stack. A lone root entry
    (first, indent 0, ends in /) is the project root and is
    dropped. {{param}} and <param> bind to parameter defaults.
    """
    blocks = fenced_blocks(body)
    if not blocks:
        return []
    out = []
    stack = []  # [(indent, name)]
    root_seen = False
    for raw in blocks[0][1].splitlines():
        line = raw.replace("│", " ").replace("├", " ").replace("└", " ").replace("─", " ")
        if not line.strip() or line.strip().startswith("#"):
            continue
        indent = len(line) - len(line.lstrip())
        name = line.strip().split("#")[0].strip()
        if not name:
            continue
        while stack and stack[-1][0] >= indent:
            stack.pop()
        if name.endswith("/"):
            if indent == 0 and not root_seen and not out:
                root_seen = True  # the project root — not part of any path
                stack.append((indent, None))
            else:
                stack.append((indent, name[:-1]))
            continue
        parts = [n for _, n in stack if n] + [name]
        p = "/".join(parts)
        p = re.sub(r"\{\{(\w+)\}\}", lambda m: defaults.get(m.group(1), m.group(1)), p)
        p = re.sub(r"<(\w+)>", lambda m: defaults.get(m.group(1), m.group(1)), p)
        out.append(p)
    return out


def collect_files(sections, skill, scaffold_first, defaults):
    files = {}
    in_files_section = False
    for lvl, title, body in sections:
        t = norm(title)
        if lvl == 2:
            in_files_section = t == "files"
        if t.startswith("file_"):
            path = title.split(":", 1)[1].strip() if ":" in title else ""
            path = re.sub(r"\s*\([^)]*\)\s*$", "", path).strip()
            blocks = fenced_blocks(body)
            if path and blocks:
                files[path] = blocks[0][1]
        if in_files_section and lvl == 3:
            blocks = fenced_blocks(body)
            if blocks:
                files[title.strip()] = blocks[0][1]
        fm = re.search(r"file:\s*(\S+)", title)
        if fm and lvl == 3:
            blocks = fenced_blocks(body)
            if blocks:
                files.setdefault(fm.group(1), blocks[0][1])
        for info, content in fenced_blocks(body):
            pm = re.search(r"path=(\S+)", info)
            if pm and pm.group(1) != "tree":
                files.setdefault(pm.group(1), content)
    return files


# ------------------------------------------------------------ yaml out

_PLAIN_OK = set("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789._/@+- ")


def yaml_scalar(s):
    plain = (s and all(c in _PLAIN_OK for c in s) and not s.startswith(" ")
             and not s.endswith(" ") and ": " not in s and not s.endswith(":"))
    ambiguous = s.lower() in ("true", "false", "null", "yes", "no", "on", "off", "~")
    numeric = False
    for conv in (int, float):
        try:
            conv(s)
            numeric = True
        except ValueError:
            pass
    if plain and not ambiguous and not numeric:
        return s
    return json.dumps(s, ensure_ascii=False)


def render_wannier_yml(params):
    out = ['_min_version: "0.1.0"', '_templates_suffix: ".jinja"', "questions:"]
    for name, f in params:
        out.append(f"  {name}:")
        out.append(f"    type: {f.get('type', 'str')}")
        if f.get("help"):
            out.append(f"    help: {yaml_scalar(f['help'])}")
        if f.get("choices"):
            out.append("    choices: [" + ", ".join(yaml_scalar(c) for c in f["choices"]) + "]")
        default = f.get("default", "")
        if f.get("type") == "json":
            try:
                parsed = json.loads(default.replace("'", '"'))
                out.append(f"    default: {json.dumps(parsed)}")
            except Exception:
                out.append(f"    default: {yaml_scalar(default)}")
        else:
            out.append(f"    default: {yaml_scalar(default)}")
    return "\n".join(out) + "\n"


# ------------------------------------------------------------ cell build


def build_cell(spec_path, staging):
    text = Path(spec_path).read_text(encoding="utf-8")
    spec_sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    skill = Path(spec_path).stem
    lang, framework, use_case = skill_identity(spec_path)
    sections = split_sections(text)
    by_norm = {}
    for lvl, title, body in sections:
        by_norm.setdefault(norm(title), (lvl, title, body))

    preamble = text.split("## ", 1)[0]
    ident = kv_lines(preamble)
    for key in ("identity",):
        if key in by_norm:
            ident.update(kv_lines(by_norm[key][2]))
    cell_sec = kv_lines(by_norm["cell"][2]) if "cell" in by_norm else {}
    lang = cell_sec.get("lang", lang)
    framework = cell_sec.get("framework", framework)
    use_case = cell_sec.get("use_case", use_case)
    version = int(cell_sec.get("version", "1"))
    fw_display = ident.get("framework", framework)
    app_kind = ident.get("app_kind", "")
    docs_version = ident.get("docs_version", cell_sec.get("docs_version", "(unnamed)"))
    title = cell_sec.get("title", f"{fw_display} — framework template set")
    summary = cell_sec.get(
        "summary",
        f"Framework template cell for {fw_display} ({app_kind}), generated "
        f"from framework-template spec {skill} (docs_version: {docs_version}).")

    params = []
    for key in ("parameters", "template_parameters", "template_binding_parameters",
                "parameters_a_template_binding_needs", "answers"):
        if key in by_norm:
            params = parse_parameters(by_norm[key][2], framework)
            if params:
                break
    if not params and "cell" not in by_norm:
        print(f"warning: no parameters parsed from {skill}", file=sys.stderr)
    defaults = {name: f.get("default", "") for name, f in params}

    scaffold_cmds = []
    scaffold_tree_body = ""
    for key in ("scaffold_commands", "scaffold_command", "scaffold"):
        if key in by_norm:
            blocks = fenced_blocks(by_norm[key][2])
            cmds = []
            for _, c in blocks:
                first = c.strip().splitlines()[0] if c.strip() else ""
                if first.endswith("/") and not scaffold_tree_body:
                    scaffold_tree_body = "```text\n" + c + "```\n"
                else:
                    cmds.append(c)
            scaffold_cmds = cmds
            if scaffold_cmds or scaffold_tree_body:
                break
    scaffold_first = scaffold_cmds[0].strip().splitlines()[0] if scaffold_cmds else ""

    files = collect_files(sections, skill, scaffold_first, defaults)
    layout = []
    for key in ("layout", "scaffold_tree"):
        if key in by_norm:
            layout = layout_paths(by_norm[key][2], defaults)
            if layout:
                break
    if not layout and scaffold_tree_body:
        layout = layout_paths(scaffold_tree_body, defaults)
    for p in layout:
        if p not in files:
            files[p] = stub_content(p, skill, scaffold_first)
    if not files:
        raise SystemExit(f"spec {spec_path}: no file blocks and no layout — nothing to generate")

    gate_cmds = []
    for key in ("gate_commands", "gate"):
        if key in by_norm:
            gate_cmds = [c for _, c in fenced_blocks(by_norm[key][2])]
            if gate_cmds:
                break

    platform_lines = []
    for key in ("platform_build_config", "per_platform_build_config", "platform_config", "platforms"):
        if key in by_norm:
            lvl, _, body = by_norm[key]
            if key == "platforms":
                platform_lines = [l for l in body.splitlines() if l.strip().startswith("- ")]
            else:
                current = None
                for line in body.splitlines():
                    if line.startswith("### "):
                        current = line[4:].strip()
                        platform_lines.append(f"- {current}:")
                    elif line.strip():
                        platform_lines.append(f"  {line.strip()}")
            if platform_lines:
                break

    # Wannier renders only .jinja-suffixed files; a spec file
    # block carrying {{binding}} expressions is templated by
    # definition, so it is emitted with the suffix (the render
    # strips it). Verbatim blocks keep their plain name.
    files = {
        (rel + ".jinja" if "{{" in content and not rel.endswith(".jinja") else rel): content
        for rel, content in files.items()
    }

    staging = Path(staging)
    (staging / "template").mkdir(parents=True, exist_ok=True)
    (staging / "wannier.yml").write_text(render_wannier_yml(params), encoding="utf-8")
    readme = [f"# {title}", "", summary, ""]
    readme.append(
        f"Generated from framework-template spec `{skill}` (spec sha256: "
        f"{spec_sha}) by wannier's framework-cell generator "
        "(tools/gen_framework_cell.py). Do not hand-edit: edit the spec "
        "and regenerate.")
    readme.append("")
    readme.append(f"Cell version: {version}. Docs version: {docs_version}.")
    readme.append("")
    readme.append("## Parameters")
    readme.append("")
    for name, f in params:
        readme.append(f"- {name}: default `{f.get('default', '')}`"
                      + (f" — {f['help']}" if f.get("help") else ""))
    readme.append("")
    readme.append("## Scaffold commands (from the spec)")
    readme.append("")
    for c in scaffold_cmds:
        readme.append("```")
        readme.append(c.rstrip())
        readme.append("```")
    readme.append("")
    readme.append("## Platforms (from the spec)")
    readme.append("")
    readme.extend(platform_lines)
    readme.append("")
    readme.append("## Gate commands (from the spec)")
    readme.append("")
    for c in gate_cmds:
        readme.append("```")
        readme.append(c.rstrip())
        readme.append("```")
    readme.append("")
    (staging / "README.md").write_text("\n".join(readme), encoding="utf-8")
    for rel, content in sorted(files.items()):
        dest = staging / "template" / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(content, encoding="utf-8")
    address = f"cells/{lang}/templates/{framework}/{use_case}"
    meta = {"version": version}
    return address, meta


def cell_manifest(cell_dir):
    cell_dir = Path(cell_dir)
    recs = []
    for p in sorted(cell_dir.rglob("*")):
        if p.is_file():
            rel = p.relative_to(cell_dir).as_posix()
            data = p.read_bytes()
            recs.append((rel, hashlib.sha256(data).hexdigest(), len(data)))
    recs.sort(key=lambda r: r[0].encode("utf-8"))
    return recs


def freeze_of(recs):
    acc = b""
    for rel, sha, _ in recs:
        acc += rel.encode("utf-8") + b"\0" + sha.encode("ascii") + b"\n"
    return hashlib.sha256(acc).hexdigest()


def build_document(cell_dir, address, meta, provenance):
    recs = cell_manifest(cell_dir)
    yml = yaml.safe_load(Path(cell_dir, "wannier.yml").read_text(encoding="utf-8"))
    return {
        "format": "wannier-cell/1",
        "id": address,
        "version": meta["version"],
        "family": "template",
        "content_label": "sfw",
        "provenance": provenance,
        "sha256": freeze_of(recs),
        "wannier_yml": yml,
        "files": [{"path": rel, "sha256": sha, "size": size} for rel, sha, size in recs],
    }


def trees_equal(a, b):
    return ({r: s for r, s, _ in cell_manifest(a)}
            == {r: s for r, s, _ in cell_manifest(b)})


# ------------------------------------------------------------ main


def main():
    ap = argparse.ArgumentParser(description="Generate a wannier framework cell from a spec.")
    ap.add_argument("spec")
    ap.add_argument("--provenance", required=True)
    ap.add_argument("--out")
    ap.add_argument("--document")
    ap.add_argument("--catalogue-root")
    ap.add_argument("--install", action="store_true")
    ap.add_argument("--check", metavar="CELLDIR")
    args = ap.parse_args()
    provenance = json.loads(Path(args.provenance).read_text(encoding="utf-8"))

    if args.check:
        with tempfile.TemporaryDirectory() as tmp:
            address, _ = build_cell(args.spec, tmp)
            ok = trees_equal(tmp, args.check)
            print(f"check {address}: {'IDENTICAL' if ok else 'DIFFERS'}")
            return 0 if ok else 1
    if not args.out:
        raise SystemExit("--out is required (or use --check)")
    out = Path(args.out)
    if out.exists() and any(out.iterdir()):
        raise SystemExit(
            f"--out {args.out} already exists and is not empty — generation "
            "never merges into a standing tree (stale files would enter the "
            "freeze); name a fresh directory")
    address, meta = build_cell(args.spec, args.out)
    document = build_document(args.out, address, meta, provenance)
    if args.document:
        Path(args.document).write_text(
            json.dumps(document, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(f"cell {address} freeze {document['sha256']} files {len(document['files'])}")
    if args.install:
        if not args.catalogue_root:
            raise SystemExit("--install needs --catalogue-root")
        dest = Path(args.catalogue_root) / address
        if dest.exists():
            if trees_equal(args.out, dest):
                print(f"install: {dest} already stands, byte-identical — no-op")
            else:
                raise SystemExit(
                    f"install: {dest} already exists with different content — "
                    "regeneration of an enrolled cell is a governed act; refusing to overwrite")
        else:
            shutil.copytree(args.out, dest)
            print(f"install: cell copied to {dest}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
