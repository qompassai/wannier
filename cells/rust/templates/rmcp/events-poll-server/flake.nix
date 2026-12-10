# events-poll-server — wannier template cell (Rust × rmcp).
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
  description = "events-poll-server — MCP Events server template — poll mode only (SEP-3415)";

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
        description = "events-poll-server — MCP Events server template — poll mode only (SEP-3415)";
        format = "wannier-cell/1";
        framework = "rmcp";
        language = "rust";
        license = "Apache-2.0";
        name = "events-poll-server";
        path = "cells/rust/templates/rmcp/events-poll-server";
        revision = "0d99959eb42c9a88fd3843edded0ca6c72c7bec1";
        source = "estate-authored";
        useCase = "events-poll-server";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "events-poll-server-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
