# Wannier — live census of record, 2026-12-19 (GQ-05 refresh)

Every load-bearing fact in SKILL.md traces to one of these
artefacts, read live on primo via read-only commands
(`primo-ssh`: cat, ls, rg, git log/status, `--version`,
`--help`, `catalogue list`) in the refresh act. No service
was started. Nothing here comes from the pre-refresh skill
or from memory.

## Artefacts read

1. **primo `/opt/wannier/bin/wannier`**
   - `--version` → `wannier 0.4.0`
   - sha256 `675b78c01d4e54fae2571a5c2459bfbcfed5da72b34ace676177e7a68cedc056`
   - `--help` → 8 commands: copy, update, recopy,
     check-update, verify, scaffold, serve, catalogue
     (plus help). Per-verb `--help` one-liners are quoted
     in SKILL.md's CLI table.
   - `catalogue --help` → subcommands list, get, validate,
     resolve, enrol; `--root <ROOT>` option.
   - `catalogue list` → JSON with `"count": 127`.

2. **primo `/opt/wannier/specs/agent-card.json`**
   - version `0.4.0`; name "Wannier"; description "Qompass
     SFW template registry + scaffolding MCP, freeze-hashed.
     Boudoir's twin."
   - generatedFrom: gunsmith 0.7.0, 2026-12-15,
     sourceCommit `619c7be`
   - registryName `io.github.qompassai/wannier`;
     implementation rmcp; invocation command
     `/opt/wannier/bin/wannier`, args `["serve"]`,
     transport stdio, protocolEra `2026-07-28`
   - tools: catalogue_get, catalogue_list, template_enrol,
     template_resolve, template_validate

3. **primo `/opt/wannier/specs/server.json`**
   - name `io.github.qompassai/wannier`, version `0.4.0`,
     same generatedFrom stamp as the card.
   - versionNote: "Development register 0.4.0 (two-register
     versioning: no 1.0 claim). 0.4.0 adds the MCP Apps
     catalogue browser … serves one ui:// surface -
     ui://wannier/catalogue-browser … linked from the
     catalogue_list definition's _meta.ui.resourceUri.
     Tool text results are byte-identical with and without
     Apps negotiation."

4. **Catalogue move (2026-12-16)**
   - `/opt/wannier/specs/catalogue` is now a 622-byte
     tombstone FILE: "wannier catalogue moved 2026-12-16
     (fleet-integration item6a, XDG tranche T2). The
     catalogue data of record now lives at
     /home/phaedrus/.local/share/wannier/catalogue …
     6490 entries [verified-move manifest count] … a stale
     --root / WANNIER_ROOT pointing here fails loudly."
   - Live data home primo `~/.local/share/wannier/catalogue`:
     `catalogue.yml` (29,891 bytes, 2026-12-16) + `cells/`;
     4,705 files total under the root (find -type f).
   - `wannier catalogue --root ~/.local/share/wannier/catalogue list`
     → count 127, first ids cells/android-template,
     cells/angle-template, cells/ansible-template.

5. **primo `~/.config/wannier/wannier.toml`**
   - Read by `wannier serve` and the `catalogue` hand
     surface; pins
     `catalogue_root = "/home/phaedrus/.local/share/wannier/catalogue"`,
     under the `--root` flag / WANNIER_ROOT env override.
     Missing file is not an error; malformed file or
     unknown key refuses.

6. **primo mirror `~/.GH/Qompass/wannier`**
   - HEAD `619c7be36e20507174981718ecb995e8ab8bde90`
     ("cells: template agent-state tree .ai/ -> .agents/
     (atomic .agents cutover Phase 2)") — matches the
     card's sourceCommit `619c7be`.
   - Branch `pax/agents-cutover-phase2-20261211`; worktree
     DIRTY at census time (modified flake.nix, src/config.rs,
     src/gitx.rs, src/lib.rs, src/ops.rs, src/render.rs,
     src/report.rs; untracked .well-known/,
     cells/rust/templates/, server.json).
   - Cargo.toml carries `version = "0.1.0"` — residual
     against the 0.4.0 register, named in SKILL.md.

7. **hatch `~/workspace/wannier-refresh-20261215/RECORD.md`**
   (history, not live state)
   - 2026-12-15 refresh: installed binary already 0.4.0;
     catalogue 90 → 116 entries; gpui/dual-app cell
     freeze-verified (`e332c492…`); MCP probe read back
     the same 5 tools; suite 46/0 at the seat tip.

## Superseded pre-refresh claims (struck)

- "0.2.0, verified 2026-12-08" → live 0.4.0.
- Branch `pax/wannier-mcp-20261208` @ `3432001` → mirror
  HEAD `619c7be3…` on `pax/agents-cutover-phase2-20261211`.
- "83 entries, 3,191 files" at
  `/opt/wannier/specs/catalogue` → 127 entries at primo
  `~/.local/share/wannier/catalogue` (4,705 files); the
  /opt path is a tombstone file.
- "suite 35/0" → the 2026-12-15 record reports 46/0 at
  its tip; no suite was re-run in this refresh.
