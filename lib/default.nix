# wannier lib — pure Nix functions over the cell catalogue.
#
# Consumers: this repo's flake (checks.cells verifies the catalogue
# through these functions) and any downstream flake that imports
# wannier's `lib` output to enumerate the cells it ships.
#
# The cell set is read from ../cells at evaluation time; every cell
# is a directory carrying wannier.yml and a template/ tree (the cell
# contract, SPEC E-5/E-6 in the scaffolder spec of record).
{ lib }:

let
  cellsDir = ../cells;

  # Sorted names of all cell directories under ../cells.
  cellNames = lib.sort builtins.lessThan (
    lib.attrNames (
      lib.filterAttrs (_name: type: type == "directory")
        (builtins.readDir cellsDir)
    )
  );

  cellPath = name: cellsDir + "/${name}";

  hasCellManifest = name: builtins.pathExists (cellPath name + "/wannier.yml");

  hasCellTemplate = name: builtins.pathExists (cellPath name + "/template");

  # Cells that break the cell contract (no manifest or no template
  # tree). Empty in a healthy tree; checks.cells fails on any entry.
  missingCells = lib.filter
    (name: !(hasCellManifest name && hasCellTemplate name))
    cellNames;
in
{
  inherit
    cellNames
    cellPath
    hasCellManifest
    hasCellTemplate
    missingCells
    ;

  cellCount = builtins.length cellNames;
}
