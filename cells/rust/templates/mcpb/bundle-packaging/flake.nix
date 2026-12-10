# bundle-packaging — wannier template cell (Rust × mcpb).
#
# This flake is the cell's own: it exposes the template in the
# flake-templates idiom and carries the cell's canonical metadata
# in ONE attrset, every field in alphabetical order (Owner
# requirement, 2026-12-09). The rendered project carries its own
# flake (template/flake.nix.jinja); this one is never rendered.
#
# Metadata field set: the full set the wannier TEMPLATE-STANDARD
# implies (identity, licence, taxonomy, pins/versions, render
# address, publish ecosystem), following the field set and idiom
# of the sibling mcp-app-server cell, which received the same
# requirement directly. Landed before the template-flakes census
# record (~/workspace/template-flakes-20261209/RECORD.md)
# existed — the census lane reconciles against this set.
#
# Estate pins: nixpkgs pinned to the estate revision (the
# wannier repo flake's pin, proven by phlow's flake.lock,
# 2026-12-02).
{
  description = "wannier cell: MCPB packaging add-on template";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};

      # Canonical template metadata — fields in alphabetical order.
      metadata = {
        address = "wannier copy <wannier-repo>//cells/rust/templates/mcpb/bundle-packaging <dst>";
        author = "Qompass AI";
        description = "A cross-cutting MCPB packaging add-on: manifest shape + bundle layout any server template can adopt";
        ecosystem = "crates-io";
        framework = "mcpb";
        homepage = "https://qompass.ai";
        language = "rust";
        license = "Apache-2.0";
        name = "bundle-packaging";
        owner = "qompassai";
        protocolEra = "2026-07-28";
        repository = "https://github.com/qompassai/wannier";
        specification = "MCPB bundle packaging (modelcontextprotocol/mcpb)";
        specificationVersion = "manifest_version 0.3; mcpb @ 70fe3b34cd6dff1b3bba046638edc72a6467a4fb (read 2026-12-09)";
        taxonomy = "language rust · framework mcpb · use-case bundle-packaging";
        title = "MCPB packaging add-on — bundle-ready packaging for any server template";
        useCase = "bundle-packaging";
        version = "0.1.0";
        versionsIncluded = "Rust std-only core; manifest_version 0.3; server types node | python | binary | uv";
      };

      devShell = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [
          pkg-config
          cargo
          rustc
          rustfmt
          clippy
        ];
        buildInputs = with pkgs; [ ];
      };
    in
    {
      # The template, exposed in the flake-templates idiom.
      templates.default = {
        path = ./.;
        description = metadata.description;
        welcomeText = ''
          # ${metadata.title}

          Render with wannier (the address of record):
            ${metadata.address}
        '';
      };

      # The canonical metadata, machine-readable for censuses.
      templateMetadata = metadata;

      devShells.${system}.default = devShell;

      checks.${system}.devShell = devShell;
    };
}
