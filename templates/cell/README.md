# New wannier cell — starter

A starter for a **wannier cell**: a template directory for the
estate's scaffolder. A cell is a directory carrying:

- `wannier.yml` — the manifest: `_min_version`, plus `questions`
  (typed, with help text and defaults) whose answers drive rendering;
- `template/` — the tree that becomes the generated project. Files
  ending in `.jinja` render against the answers (and the reserved
  values); everything else copies verbatim.

## Instantiate this starter

With Nix (this directory is registered as the `cell` template in
wannier's flake):

```sh
nix flake new -t github:qompassai/wannier#cell <new-cell-dir>
```

Or with wannier itself, from a checkout of the wannier repo:

```sh
wannier copy templates/cell <new-cell-dir>
```

## Make it yours

1. Rename the cell directory to the cell's name and move it under
   `cells/` in the wannier repo.
2. Edit `wannier.yml`: declare every question your templates need.
   Answers are recorded in the generated project's
   `.wannier-answers.yml`; `secret: true` answers are used at render
   time and never recorded.
3. Fill `template/` with the project skeleton. Use
   `{{ project_name }}`-style Jinja expressions in `.jinja` files.
4. Register the cell in `catalogue.yml` (path + the commit that
   introduces it, per the catalogue's pinned-ref discipline).
5. Verify: `wannier verify` on a project generated from the cell,
   and `nix flake check` in the wannier repo (its cells check
   confirms every cell carries `wannier.yml` and `template/`).
