# server-card — wannier template cell (Rust × rmcp).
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
  description = "server-card — Server Card generation template (SEP-2127)";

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
        description = "server-card — Server Card generation template (SEP-2127)";
        format = "wannier-cell/1";
        framework = "rmcp";
        language = "rust";
        license = "Apache-2.0";
        name = "server-card";
        path = "cells/rust/templates/rmcp/server-card";
        revision = "304ea5afe765d266eff6918f96cee521862379bb";
        source = "estate-authored";
        useCase = "server-card";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "server-card-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
