{
  description = "mcp-app-repo — Rust × rmcp consolidated fleet-shape template (MCP Apps + full repo shape)";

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
        description = "mcp-app-repo — Rust × rmcp consolidated fleet-shape template (MCP Apps + full repo shape)";
        format = "wannier-cell/1";
        framework = "rmcp";
        language = "rust";
        license = "Apache-2.0";
        name = "mcp-app-repo";
        path = "cells/rust/templates/rmcp/mcp-app-repo";
        revision = "ec32f6c21b805daa19fef09c1c230b064c6f3704";
        source = "estate-authored";
        useCase = "mcp-app-repo";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "mcp-app-repo-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
