# protobuf — native language cell

Created 2026-12-09 by the wannier framework-template programme
(tranche 2) for the Protobuf × gRPC + Buf contract cell — the first
cell in this language directory. Unlike the folded language cells
(typescript, go, rust, …), this directory is **native**: it was not
folded from a standalone language repo, so it carries no `fold:`
provenance and only the minimal shape the cell needs:

- `wannier.yml` — language-cell manifest (no questions; the cell
  carries its own).
- `template/frameworks/` — the framework documentation entries
  (CELL-SHAPE §5.4), following the bevy entry shape under
  `cells/rust/template/frameworks/`.
- `templates/grpc-buf/contract/` — the framework template cell.

The base language payload a folded cell carries under `template/`
(full repo boilerplate) does not exist here yet; if a protobuf base
template is ever commissioned, it lands under `template/` beside
`frameworks/` without moving the cell.
