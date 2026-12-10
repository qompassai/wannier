# task-server — wannier template cell (Rust × rmcp).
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
  description = "wannier cell: Rust × rmcp MCP Tasks server template";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};

      # Canonical template metadata — fields in alphabetical order.
      metadata = {
        address = "wannier copy <wannier-repo>//cells/rust/templates/rmcp/task-server <dst>";
        author = "Qompass AI";
        description = "An rmcp MCP server whose long-running tool runs are MCP Tasks (SEP lineage via ext-tasks)";
        ecosystem = "crates-io";
        framework = "rmcp";
        homepage = "https://qompass.ai";
        language = "rust";
        license = "Apache-2.0";
        name = "task-server";
        owner = "qompassai";
        protocolEra = "2026-07-28";
        repository = "https://github.com/qompassai/wannier";
        specification = "MCP Tasks (io.modelcontextprotocol/tasks; SEP-2663 lineage via ext-tasks)";
        specificationVersion = "Beta; ext-tasks @ 09781e83a0ff0367b7df591ceb21ad9562d0e229 (read 2026-12-09)";
        taxonomy = "language rust · framework rmcp · use-case task-server";
        title = "Rust × rmcp MCP Tasks server template";
        useCase = "task-server";
        version = "0.1.0";
        versionsIncluded = "rmcp 3.8.0; tokio 1.54.1; serde 1.0.230; serde_json 1.0.157";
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
