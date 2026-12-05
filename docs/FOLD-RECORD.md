# Template fold record — 2026-11-30

Owner order (2026-11-30 13:30 PT): every repo with 'template' in its name is folded into
qompassai/wannier, and each repo whose fold verifies is then deleted.
Execution: coordinator-gated, Git Data API via the legacy-github-personal connector.
Own-repo clone pre-clearance (2026-11-30) covered processing of the Owner's repos; no execution-risk flag required a stop in this run.

## Method

- Census: CENSUS.md beside this file (50 candidates: 48 qompassai, 2 NTRanch, 0 PhaedrusFlow personal).
- Cell format (wannier SPEC / fixture conventions): each source repo's complete default-branch tree
  sits byte-identical under `cells/<name>/template/`; the cell root carries exactly two format
  additions — `wannier.yml` (manifest with fold provenance) and `README.md` (provenance note).
  These two files per cell are the only exceptions to blob-for-blob equality, and they are additions,
  never transformations: no source file was altered, renamed, or dropped.
- One commit per source repo (message names source + HEAD sha); `catalogue.yml` at the wannier root
  registers all 48 cells, each ref pinned to its fold commit (SPEC E-1.5).
- Verification (the deletion gate): mechanical comparison of each source tree's blob map
  (path + blob sha + mode, GitHub trees API) against wannier's pushed tree at the catalogue HEAD
  (`925425aec59c95c70599ef03b4fd585c4f0e1fec`). PASS requires zero missing, zero extra, zero differing.

## DOI / release-carrying repos — named before any deletion

- **qompassai/qtemplate carried a live Zenodo DOI** — version DOI 10.5281/zenodo.16298503,
  concept DOI 10.5281/zenodo.16170099 (record verified via the Zenodo API, created 2025-07-22).
  The Zenodo record persists independently of the GitHub deletion below.
- All 48 folded repos carried `.zenodo.json` furniture; repos with GitHub releases:
  Qompass-Template (2), angle-template (1), ansible-template (1), azure-template (1), containers-template (1), cuda-template (1), deno-template (1), dns-template (1), git-template (1), gnupg-template (1), gtemplate (27), gtk-template (1), hyprland-template (1), k8s-template (1), mariadb-template (1), maven-template (1), mesa-template (1), mojo-template (27), mysql-template (1), neomutt-template (1), network-template (1), nginx-template (1), obs-template (1), pam-template (1), pipewire-template (1), psql-template (1), pub_template (27), qtemplate (27), rtemplate (27), salesforce-template (1), sqlite-template (1), tauri-template (1), templates (26), terraform-template (1), tor-template (1), typescript-template (1), unreal-template (1), valkey-template (1), vite-template (1), volta-template (1), vulkan-template (1), wasm-template (1), wayland-template (1), ztemplate (27).
  No README besides qtemplate's carried a DOI badge, and Zenodo public-API spot checks found no
  other deposits. GitHub releases themselves do not survive repo deletion; their content (tags at
  release time) is the source tree folded here at HEAD.

## Per-repo verdicts and deletions

| Source repo | Source HEAD | Cell | Files | Fold commit | Verdict | Deleted (DELETE / GET-after) |
|---|---|---|---|---|---|---|
| qompassai/android-template | c3a4c78 | cells/android-template | 29 | 0a6903c | PASS | 204 / 404 |
| qompassai/angle-template | 0bbfb41 | cells/angle-template | 21 | 9fa0e69 | PASS | 204 / 404 |
| qompassai/ansible-template | 19b0c8e | cells/ansible-template | 23 | 36f71e7 | PASS | 204 / 404 |
| qompassai/azure-template | ef846cb | cells/azure-template | 21 | 4fe7cc5 | PASS | 204 / 404 |
| qompassai/containers-template | 9e6a61a | cells/containers-template | 22 | b477295 | PASS | 204 / 404 |
| qompassai/cuda-template | fa9d789 | cells/cuda-template | 22 | 886f053 | PASS | 204 / 404 |
| qompassai/deno-template | c3025a1 | cells/deno-template | 22 | e339e5f | PASS | 204 / 404 |
| qompassai/dns-template | e953312 | cells/dns-template | 22 | 3770265 | PASS | 204 / 404 |
| qompassai/git-template | 7f772f4 | cells/git-template | 22 | e04ca90 | PASS | 204 / 404 |
| qompassai/gnupg-template | 6b5c9ba | cells/gnupg-template | 22 | e32a8e6 | PASS | 204 / 404 |
| qompassai/gtemplate | 0aa0137 | cells/gtemplate | 20 | d561344 | PASS | 204 / 404 |
| qompassai/gtk-template | b86edb6 | cells/gtk-template | 22 | 18cbc4b | PASS | 204 / 404 |
| qompassai/hyprland-template | 4f097eb | cells/hyprland-template | 21 | c14886a | PASS | 204 / 404 |
| qompassai/k8s-template | 98cd72e | cells/k8s-template | 22 | a94f3ce | PASS | 204 / 404 |
| qompassai/language-template | 2606a55 | cells/language-template | 30 | 7cdfdb3 | PASS | 204 / 404 |
| qompassai/mariadb-template | 58e3273 | cells/mariadb-template | 22 | b0cd0de | PASS | 204 / 404 |
| qompassai/maven-template | 90b0c65 | cells/maven-template | 21 | fe3eb2b | PASS | 204 / 404 |
| qompassai/mesa-template | 99c2c71 | cells/mesa-template | 21 | c9e22c6 | PASS | 204 / 404 |
| qompassai/mojo-template | e0b29f3 | cells/mojo-template | 29 | 5962479 | PASS | 204 / 404 |
| qompassai/mtemplate | f7b07e7 | cells/mtemplate | 12 | 68d2ce9 | PASS | 204 / 404 |
| qompassai/mysql-template | a4d4bd4 | cells/mysql-template | 22 | 878f0ab | PASS | 204 / 404 |
| qompassai/neomutt-template | 8200ef6 | cells/neomutt-template | 21 | bfceb06 | PASS | 204 / 404 |
| qompassai/network-template | a004534 | cells/network-template | 21 | 7d18216 | PASS | 204 / 404 |
| qompassai/nginx-template | ae82a82 | cells/nginx-template | 22 | b9f56f7 | PASS | 204 / 404 |
| qompassai/obs-template | cf7656d | cells/obs-template | 21 | c406772 | PASS | 204 / 404 |
| qompassai/pam-template | f9f77a0 | cells/pam-template | 21 | 66c443d | PASS | 204 / 404 |
| qompassai/pipewire-template | 736be57 | cells/pipewire-template | 21 | 13763e7 | PASS | 204 / 404 |
| qompassai/psql-template | d660ee4 | cells/psql-template | 22 | 2858d64 | PASS | 204 / 404 |
| qompassai/pub_template | 762ab4a | cells/pub_template | 57 | 10a0377 | PASS | 204 / 404 |
| qompassai/Qompass-Template | 3751caf | cells/qompass-template | 18 | 310d126 | PASS | 204 / 404 |
| qompassai/qtemplate | f5950b7 | cells/qtemplate | 19 | 58fae30 | PASS | 204 / 404 |
| qompassai/rstemplate | 8627a74 | cells/rstemplate | 14 | c97db4e | PASS | 204 / 404 |
| qompassai/rtemplate | a8be0c6 | cells/rtemplate | 24 | 185056f | PASS | 204 / 404 |
| qompassai/salesforce-template | ed7e22f | cells/salesforce-template | 22 | 4ffdaef | PASS | 204 / 404 |
| qompassai/sqlite-template | a1c16a3 | cells/sqlite-template | 21 | f9f7f45 | PASS | 204 / 404 |
| qompassai/tauri-template | 0b16efa | cells/tauri-template | 22 | b0c02ce | PASS | 204 / 404 |
| qompassai/templates | 6022968 | cells/templates | 23 | 0539634 | PASS | 204 / 404 |
| qompassai/terraform-template | c7898f6 | cells/terraform-template | 23 | 77e1e84 | PASS | 204 / 404 |
| qompassai/tor-template | b29cbd9 | cells/tor-template | 22 | d3d6d62 | PASS | 204 / 404 |
| qompassai/typescript-template | 757ae0e | cells/typescript-template | 22 | 7003178 | PASS | 204 / 404 |
| qompassai/unreal-template | 9010ea0 | cells/unreal-template | 21 | 9316fbb | PASS | 204 / 404 |
| qompassai/valkey-template | 671f4bc | cells/valkey-template | 21 | d48874e | PASS | 204 / 404 |
| qompassai/vite-template | fd65434 | cells/vite-template | 21 | 580d73b | PASS | 204 / 404 |
| qompassai/volta-template | b93b1a8 | cells/volta-template | 22 | 50f6b99 | PASS | 204 / 404 |
| qompassai/vulkan-template | 0ee08d7 | cells/vulkan-template | 22 | 9406c16 | PASS | 204 / 404 |
| qompassai/wasm-template | 7fdf861 | cells/wasm-template | 22 | f57c6ae | PASS | 204 / 404 |
| qompassai/wayland-template | df457c5 | cells/wayland-template | 21 | dbf0843 | PASS | 204 / 404 |
| qompassai/ztemplate | 932d578 | cells/ztemplate | 20 | d438246 | PASS | 204 / 404 |

Wannier catalogue commit: 925425aec59c95c70599ef03b4fd585c4f0e1fec. Final wannier HEAD also carries this record at docs/FOLD-RECORD.md.

## The `templates` repo (aggregation check)

qompassai/templates (23 files): 11 files share blobs with other folded repos (org spine / .ai memory
furniture also present in Qompass-Template, pub_template, gtemplate) and 12 files are unique blobs.
Its complete tree was folded verbatim like every other repo, so nothing unique was lost and no
de-duplication was performed inside its cell.

## HELD — not folded, not deleted

- **NTRanch/game_templates** (170 files, Godot game scaffolding, HEAD b40cc1e) and
  **NTRanch/page-templates** (5 files, HEAD fb7e497; contains an explicit `nsfw/` subtree):
  NTRanch-origin content is unclassified, and Bloch law defaults unclassified NTRanch-origin
  material to NSFW; reclassification is a gated Owner act. Folding either into the public
  qompassai/wannier would breach the lane wall, and this commission's deletion route names only
  qompassai repos. Both await an Owner classification ruling (and, if ruled SFW, a fold+delete
  follow-up; if NSFW, their fold target would be an NTRanch-side home, not wannier).

## Recovery net

Primo local mirrors under ~/.GH/Qompass/ were not touched by this commission and remain the
recovery net for the deleted repos; every deleted repo's full tree is also preserved in wannier
under its cell, and the cached source trees used for verification are in the workspace record
directory (trees/).

## Addendum — 2026-11-30: NTRanch/game_templates folded (Owner SFW classification)

- **Classification ruling:** NTRanch/game_templates was HELD from the original fold as
  unclassified NTRanch-origin material. On 2026-11-30 the Owner classified it **SFW**
  (reclassification act under Bloch law), clearing its fold into qompassai/wannier and its
  deletion under the same discipline as the 48 repos above. NTRanch/page-templates remains
  HELD and was not touched.
- **Fold:** NTRanch/game_templates @ b40cc1eacddd338a664fd2a872cd41ce42c36227 → cells/game_templates
  (170 files, complete source tree byte-identical under template/; wannier.yml + README.md
  at the cell root), fold commit 76710c9a2cebdc5b4c544610aed2c32df80895a5, catalogue commit
  04ff0e0cce9fec417b6a18d0578abe2728d8a600 (catalogue.yml entry pinned to the fold commit).
- **Verification (the deletion gate):** PASS at the fold HEAD and PASS again at the catalogue
  HEAD — zero missing, zero extra, zero differing blobs (path + blob sha + mode).

## Addendum — 2026-11-30: language repos folded (Owner language-consolidation order)

- **Order:** Owner, 2026-11-30 14:22 PT — fold the language-specific repos of the qompassai
  org (e.g. yaml, Lua) into wannier and remove the folded repos, under the same discipline
  as the template fold above. Census of the full org: 202 repos; classification
  23 FOLD / 17 HELD / 162 EXCLUDED (full census + per-repo basis in the local record,
  ~/workspace/wannier-language-fold-20261130/CENSUS.md).
- **Fold:** 23 repos, one commit each, complete source trees byte-identical under
  cells/<name>/template/ with wannier.yml + README.md at each cell root; catalogue commit
  84fd64054b652f8a522c6392ff69f27defce9a0e registers all 23 cells (72 entries total), refs pinned to the
  fold commits (SPEC E-1.5).
- **Verification (the deletion gate):** mechanical blob-map comparison (path + blob sha +
  mode) run twice — at the fold HEAD (49f4ecb4aad0bb72d123556cf08b47c80d881479) and again at
  the catalogue HEAD (84fd64054b652f8a522c6392ff69f27defce9a0e): **23 PASS, 0 FAIL** both runs, zero
  missing / zero extra / zero differing blobs for every repo.
- **DOI disclosure:** all 23 repos carry .zenodo.json furniture and 21 of 23 carry GitHub
  releases (c- none; json and qgo one each), but **no repo carries a DOI**: no README DOI
  badges, and CITATION.cff / citation.bib / .zenodo.json record no DOI for any of them (the
  bib files are auto-generated with an empty doi field; qgo's states "Not yet indexed by
  Zenodo"). A direct Zenodo API query from the execution environment was refused
  (HTTP 403), so a deposit not referenced from its repo cannot be fully excluded; by the
  template-fold precedent (the only deposit found there, qtemplate's, was the one repo
  carrying a README DOI badge) no deposit is expected for any of these 23. GitHub releases
  themselves do not survive repo deletion; their content (tags at release time) is the
  source tree folded here at HEAD.
- **HELD (not folded, not deleted):** latex (personal CV/résumé material), svg (SVG icon
  asset library), hyprlua / luamake / luarocks / qluv (real tool/product codebases), nix
  (live NixOS host configuration), qpy (purpose unverifiable), turbo (unclassified), and
  the open-issue repos Diver, current, light-show, qompass, qompass.ai, radar, rose-archive,
  vongola. Full per-repo reasons in the local census record.

| Source repo | Source HEAD | Cell | Files | Fold commit | Verdict | Deleted |
|---|---|---|---|---|---|---|
| qompassai/c | 76497be | cells/c | 41 | f3960ec | PASS | (deleted after this record — see the local record) |
| qompassai/c- | 1bc512d | cells/c- | 35 | 7f91340 | PASS | (deleted after this record — see the local record) |
| qompassai/cpp | d19c6d0 | cells/cpp | 41 | 517da0a | PASS | (deleted after this record — see the local record) |
| qompassai/css | 8c0120d | cells/css | 42 | 5d13ad2 | PASS | (deleted after this record — see the local record) |
| qompassai/go | 0884efe | cells/go | 50 | 045e16d | PASS | (deleted after this record — see the local record) |
| qompassai/haskell | d53fe0b | cells/haskell | 43 | 5bd3871 | PASS | (deleted after this record — see the local record) |
| qompassai/html | 9ec4b6c | cells/html | 43 | 8e5ba52 | PASS | (deleted after this record — see the local record) |
| qompassai/java | 13b63ed | cells/java | 41 | 06d787a | PASS | (deleted after this record — see the local record) |
| qompassai/js | 8dc03c2 | cells/js | 47 | 72e6590 | PASS | (deleted after this record — see the local record) |
| qompassai/json | ee9491c | cells/json | 35 | c14418a | PASS | (deleted after this record — see the local record) |
| qompassai/Lua | e813e9f | cells/lua | 142 | 3fd45d1 | PASS | (deleted after this record — see the local record) |
| qompassai/markdown | 9b35b1e | cells/markdown | 18 | 75fb693 | PASS | (deleted after this record — see the local record) |
| qompassai/Mojo | f2bd509 | cells/mojo | 63 | 4b96b8a | PASS | (deleted after this record — see the local record) |
| qompassai/php | 3c05fdf | cells/php | 44 | a4607a0 | PASS | (deleted after this record — see the local record) |
| qompassai/Python | f5a8214 | cells/python | 90 | fcabd88 | PASS | (deleted after this record — see the local record) |
| qompassai/qgo | 079f977 | cells/qgo | 18 | a9c29b1 | PASS | (deleted after this record — see the local record) |
| qompassai/Rust | 332c1ee | cells/rust | 239 | cc14c45 | PASS | (deleted after this record — see the local record) |
| qompassai/scala | 0f9af0c | cells/scala | 103 | e826eae | PASS | (deleted after this record — see the local record) |
| qompassai/Shell | a674648 | cells/shell | 119 | 268f711 | PASS | (deleted after this record — see the local record) |
| qompassai/typescript | cb77051 | cells/typescript | 17 | 5078c53 | PASS | (deleted after this record — see the local record) |
| qompassai/wasm | 7c950fd | cells/wasm | 19 | bd83026 | PASS | (deleted after this record — see the local record) |
| qompassai/yaml | 2692b8a | cells/yaml | 140 | a0f6830 | PASS | (deleted after this record — see the local record) |
| qompassai/Zig | 35ea745 | cells/zig | 55 | 49f4ecb | PASS | (deleted after this record — see the local record) |

## Vulkan fold — qompassai/Vulkan (2026-12-01)

Owner order (2026-12-01 07:23 PT): fold qompassai/vulkan into wannier, with
templates for SFW game/animation assets. Execution: Git Data API via the
legacy-github-personal connector, same machinery and discipline as the folds
above. Full record: `~/workspace/wannier-vulkan-fold-20261201/RECORD.md`.

- **Census:** qompassai/Vulkan @ `d35dc7d420445f3eb703378fc4cb136db952d23f`
  (branch `main`), 140 blobs, Apache-2.0, description "Qompass AI Vulkan
  setup". Content is a Vulkan loader/SDK **environment** repo: an XDG config
  tree (`.config/vulkan/**` — ICD manifests, layer manifests, device
  profiles, vkconfig configurations, a vendored Khronos registry), a parallel
  `vulkan/` tree (loader settings, vkconfig presets, host symlinks), setup
  scripts, and org furniture. It contains **no shader sources and no game
  code**, so the SFW game/animation templates below are environment/preset
  templates — the material the repo actually carries; no shader content was
  invented for it. No NSFW content anywhere in the source (Bloch check on the
  full census); nothing from any NTRanch-side work entered these cells.
- **cells/vulkan** — verbatim fold: complete source tree byte-identical under
  `template/` (140 files) + `wannier.yml` + `README.md`. Fold commit
  `098ef20d7a18b0e85317056c9aa6d60ececb4fdc`.
- **cells/vulkan-game-env** — derived SFW game/animation environment template
  (67 files): `.config/vulkan/**` + `.config/vk_layer_settings.txt` +
  `scripts/quickstart.sh`. Exclusions: `.config/vulkan/registry/` (vendored
  Khronos registry — preserved in the verbatim cell) and
  `lunarg-vkconfig/vkconfig.jsonc` (vkconfig UI state carrying one machine's
  local paths). Fold commit `9d30c2a5da26ad3f62d74accddf91ba1ed27a01d`.
- **cells/vulkan-vkconfig** — derived vkconfig preset template (9 files):
  `vulkan/lunarg-vkconfig/configurations/**` +
  `vulkan/loader_settings.d/vk_loader_settings.json`; the `vkconfig.json`
  state file excluded (machine-local paths). Fold commit
  `51f411ec8625667be79cf96f4998ab1b6e2fe2ed`.
- **Catalogue:** commit `7893e0acfa99de2055eb708f7a8d2c4f2c059f12` registers
  all three cells, refs pinned to their fold commits (75 cells total).
- **Verification:** mechanical blob-map comparison (path + blob sha + mode)
  of each cell against the source tree / subset definition, at the fold HEAD
  and again at the catalogue HEAD — PASS for all three cells (142 / 69 / 11
  files incl. cell-root additions; zero missing, zero extra, zero differing).
  Reference census over the derived cells: zero references to source paths
  not carried (host/SDK paths in manifests are loader-resolved at run time);
  a planted dangling reference in a scratch copy was caught by the census
  before landing. Wannier gate suite (`cargo test --release`) re-measured:
  baseline at `1d4fdd5` 18 passed / 0 failed; on the landed tree identical,
  18 / 0. End-to-end control with the wannier tool itself: `copy` renders
  cells/vulkan-game-env (67 files) and cells/vulkan-vkconfig (9 files)
  cleanly; cells/vulkan refuses at copy time because the source tree carries
  11 host symlinks under `template/vulkan/` and wannier refuses non-regular
  files — fail-closed, and shared with the earlier folded cells/shell (35
  symlinks), cells/js and cells/zig; the derived cells carry the usable
  material as regular files.
- **Source repo disposition:** NOT deleted, NOT archived (this lane's
  instruction). qompassai/Vulkan carries 24 GitHub releases and `.zenodo.json`
  furniture (no DOI found in the repo). Recommendation, for the Owner's
  ruling: leave it live as the upstream of record for these cells; if
  consolidation is later wanted, add a pointer README naming the wannier
  cells first, then archive (archiving preserves releases and history).

## 2026-12-03 — Six environment repos folded (k8s, nuxtjs, mariadb, mysql, neomutt, nginx)

Owner order 2026-12-03 (19:34 PT + 19:35 PT extension): fold
qompassai/k8s and qompassai/nuxtjs, then qompassai/mariadb,
qompassai/mysql, qompassai/neomutt and qompassai/nginx into wannier as
template cells, then delete the source repos. Executed via the estate
Git Data API route (identity PhaedrusFlow), following the 2026-11-30
template fold + language fold and 2026-12-01 vulkan fold precedent:
`cells/<name>/template/` byte-identical, cell root carries exactly
`wannier.yml` (fold provenance) + `README.md`, catalogue refs pinned to
fold commits.

| Cell | Source HEAD | Files | Fold commit |
|---|---|---|---|
| cells/k8s | `d9fc8636eca69b30c65d11fe3aab4e836078a8f1` | 17 | `57c6c8403684144facc14086f61fb7c5b2d56e3e` |
| cells/nuxtjs | `742b80be0e67d1f2604ed5573a313d214771aafb` | 17 | `1cdee8fd02581fe6eec05da95d9ad01d16da4b18` |
| cells/mariadb | `ffa9a768fc3d0bf163d275fd27e059d41629e8e7` | 18 | `010e8024a78129c040a745314ab84fd72f36f728` |
| cells/mysql | `37c31cb1616d1a5c63923ebafaccadd6c56cf358` | 18 | `1789b5c2ef8170800c39b34bf8271f8835796329` |
| cells/neomutt | `872772e92e801370e1cacde2bddf813d867f97f3` | 24 | `23af24c08cdcaf1820fa8585ceba14cc80e562b0` |
| cells/nginx | `c952bd4419f0af00e401ace9ed3f6bd2e6c5000f` | 21 | `1cbfb50483480c20ff8130bb8b27b7e3aca26a6e` |

Catalogue commit `3897be66c3386375a2a44692752bdd16f7ea520d` registers
all six cells (81 entries total). Verification: blob-map comparison of
each landed cell against its source tree run twice (after the fold
commits and again at the final HEAD) — 6/6 PASS, zero
missing/extra/differing; wannier's own gates (`cargo test --release`)
18 passed / 0 failed on both the pre-fold baseline and the landed tree;
all six cells render end-to-end via the landed binary's
`copy --defaults`.

**Source disposition: deletions HELD for an Owner ruling.** Each source
repo carries residue a cell cannot preserve: 25–26 GitHub releases and
26–27 tags per repo, wired to Zenodo (`.zenodo.json` declares the
latest release `isIdenticalTo` a Zenodo-archived version). The fold is
complete and double-verified; the six source repos remain live until
the Owner rules on the release/tag residue. Full record:
`~/workspace/wannier-k8s-nuxtjs-fold-20261203/RECORD.md`.
## Intel fold — qompassai/intel (2026-12-03)

Owner order (2026-12-03 06:46 PT): fold what is applicable of qompassai/intel
for NSFW work into NTRanch/boudoir and for SFW work into wannier, then delete
the repo. Execution: Git Data API via the legacy-github-personal connector,
same machinery and discipline as the folds above. Full record:
`~/workspace/intel-fold-20261203/RECORD.md`.

- **Census:** qompassai/intel @ `a359a2866218520f95b77ce640b15d6667912711`
  (branch `main`), 29 files, Apache-2.0, description "Qompass AI on Intel".
  Content is an Intel oneAPI/OpenVINO quickstart environment (flake.nix,
  scripts/quickstart.sh, .envrc), OpenVINO worked examples adapted from the
  upstream OpenVINO notebooks (openvino/: Hugging Face conversion, an MCP
  agent on Qwen-Agent, Flex.2 image generation), and org-profile/furniture
  material (profile README, FUNDING.yml, citation/Zenodo furniture, and the
  shared hygiene-program .ai/memory + AGENTS.md — byte-identical blobs to
  the same files already folded in cells/python). It contains no game code
  and no NSFW content.
- **Bloch split:** the NSFW-applicable set is EMPTY — the repo carries no
  NSFW content, no NSFW-specific tooling, and no template material of
  boudoir's kind (boudoir is the NSFW garment-template catalogue plus the
  garment-build crates); nothing was folded into boudoir. The one dual-use
  item, the Flex.2 image-generation notebook, is a generic upstream OpenVINO
  tutorial — SFW mechanism — and folds to wannier as such. All applicable
  material is SFW and lands in the three cells below.
- **cells/intel** — verbatim fold: complete source tree byte-identical under
  `template/` (29 files) + `wannier.yml` + `README.md`. Fold commit
  `4c39688049179898b5c6268addcced81bbb9f2f3`.
- **cells/intel-oneapi** — derived oneAPI/OpenVINO environment template
  (3 files): `flake.nix` + `.envrc` + `scripts/quickstart.sh`. Fold commit
  `17d833cccf6b490f06cf932bd571f3731b4d241a`.
- **cells/intel-openvino** — derived OpenVINO examples template (8 files):
  `openvino/**` complete. Fold commit
  `67f20b410f477bcefd208dd46cd04e1a58801ce6`.
- **Catalogue:** commit `fed706deaa91c93bd04042cb2d4350ac1fded31c` registers
  all three cells, refs pinned to their fold commits (78 cells total).
- **Verification:** mechanical blob-map comparison (path + blob sha + mode)
  of each cell against the source tree / subset definition — PASS for all
  three cells (31 / 5 / 10 files incl. cell-root additions; zero missing,
  zero extra, zero differing). Wannier gate suite (`cargo test --release`)
  re-measured on the landed tree: 18 passed / 0 failed, identical to the
  pre-fold baseline. End-to-end control with the wannier tool itself: `copy`
  renders all three cells cleanly (29 / 3 / 8 files) and `verify` on each
  rendered tree exits 0 with every file reported identical. Reference census
  over the derived cells: one reference to a path not carried —
  `openvino/imagegen/README.md` links the source repo's root README
  (preserved in the verbatim cell); it is noted in the cell README. The
  notebooks' `notebook_utils`/`cmd_helper` imports are fetched from the
  upstream openvino_notebooks repository at run time, as in the source.
- **DOI / release-carrying — named before any deletion:** qompassai/intel
  carries a LIVE Zenodo deposit — version DOI 10.5281/zenodo.24518684,
  concept DOI 10.5281/zenodo.17620184 (record verified via the Zenodo API,
  created 2026-11-25; it archives `intel-v2026-09-29.zip` and lists the
  GitHub repo and its v2026-09-29 release as related identifiers). The repo
  also carries 19 GitHub releases / 20 tags; releases do not survive repo
  deletion (the v2026-09-29 release tree is the one archived on Zenodo).
- **Source repo disposition:** NOT deleted by this lane. Under the fold-walk
  F-12 rule, deletion is held for the Owner's explicit word knowing the DOI
  consequence above. Precedent: qompassai/qtemplate, which carried a live
  DOI, was deleted on the Owner's order in the 2026-11-30 fold with the
  Zenodo record persisting independently — the same outcome is available
  here on the Owner's word. The primo mirror (`~/.GH/Qompass/Intel`)
  retains the full history locally regardless of the GitHub disposition.

## vrm-census fold — estate VRM census instrument (2026-12-04)

Owner tooling build-out tranche T7 (derivation of record:
`~/workspace/game-character-re-studies-20261204/TOOLING-MAP.md` row T7;
source finding: the Vesper Isles study's `ADAPTATION.md` §3 tooling
gap). Unlike the repo folds above, the source is a single
estate-authored instrument, not a repo: the study lane's stdlib
VRM/glTF census + image-extraction tool
(`game-character-re-studies-20261204/vesper-isles/tools/vrm_census.py`,
sha256 `bc9d83c64b2f819c79a806e0734cc2c3220bc9b0aa8c919791dd61cfe582d5d9`;
hash-verified copy in the primo seat
`~/.local/share/pax/game-character-re-20261204/vesper-isles/`).

- **cells/vrm-census** — `template/` carries the instrument
  (`vrm_census.py`) and its docs (`README.md`); cell root carries
  `wannier.yml` + `README.md` per the fold pattern, plus
  `GATE-RESULTS.md` and the cell-local gate suite under `tests/`
  (not part of the template payload). Fold commit
  `324c5b0746e330191f65ee981747573fc91e1c5e`.
- **Named fold change (the one deviation from byte-identity, stated
  in the cell's `wannier.yml` and in the instrument's docstring):**
  the census logic is unchanged, but GLB framing is now validated
  fail-closed — a truncated or corrupt GLB exits with a named
  `vrm_census: error: ...` message and exit code 2, never a
  traceback and never a silent partial census (the study instrument
  asserted/raised on such input), and `glb_consumed_bytes` now
  reports the real consumed framing instead of a placeholder.
- **Catalogue:** commit `c034b8f` registers the cell (79 cells
  total), ref pinned to the fold commit.
- **Verification:** cell test suite 6 passed / 0 failed (synthetic
  VRM 1.0 + 0.x fixtures read exactly, incl. both spring-bone
  generations on planted fixtures; truncated/bad-magic planted
  controls fail closed). Estate-VRM gates PASS on seraphine.vrm,
  seraphine_graded.vrm and vivienne.vrm, cross-checked against
  lumen-factory's `inspect_vrm` with full agreement on every
  overlapping field — full numbers in the cell's `GATE-RESULTS.md`.
  Wannier gate suite (`cargo test --release`) re-measured on the
  landed tree: 18 passed / 0 failed, identical to the pre-fold
  baseline. End-to-end control with the wannier tool itself: `copy`
  renders the cell (2 files) and `verify` on the rendered tree
  exits 0, the rendered tool byte-identical to the cell's.
- **Open gate (pending, not blocking):** the Main8.vrm census and
  its reconciliation against lumen's readers await re-acquisition
  of that file (deleted from primo before measurement; study
  `CENSUS.md` §8). Re-acquisition is an Owner act.
- **Source disposition:** the study tree is the record of the
  study and is not deleted or altered; nothing was pushed.
