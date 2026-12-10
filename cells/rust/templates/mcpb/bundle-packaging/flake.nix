# bundle-packaging — wannier template cell (Rust × mcpb).
#
# This flake is the cell's own: it carries the cell's canonical
# metadata in ONE attrset, every field in alphabetical order
# (Owner requirement, 2026-12-09), and exposes the template
# payload as its default package. The rendered project carries
# its own flake (template/flake.nix.jinja); this one is never
# rendered, and cell-root files never render.
#
# Metadata field set: the canonical wannier-cell set of record
# in ~/workspace/template-flakes-20261209/RECORD.md §2 (11
# fields, derived there from catalogue.yml registration,
# CELL-SHAPE taxonomy, wannier.yml license_kind, and
# TEMPLATE-STANDARD §5). Flake shape follows the same record:
# description / inputs / outputs in alphabetical order,
# outputs carrying metadata then packages, nixpkgs pinned to
# the estate revision.
{
  description = "bundle-packaging — MCPB packaging add-on — bundle-ready packaging for any server template";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in
    {
      metadata = {
        copyrightHolder = "Qompass AI";
        description = "bundle-packaging — MCPB packaging add-on — bundle-ready packaging for any server template";
        format = "wannier-cell/1";
        framework = "mcpb";
        language = "rust";
        license = "Apache-2.0";
        name = "bundle-packaging";
        path = "cells/rust/templates/mcpb/bundle-packaging";
        revision = "1e5f801aaee5253ba4278a0f1aa6ea7f663c546e";
        source = "estate-authored";
        useCase = "bundle-packaging";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "bundle-packaging-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
