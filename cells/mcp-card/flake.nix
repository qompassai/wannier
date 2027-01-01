{
  description = "mcp-card — the unified MCP card standard cell";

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
        description = "mcp-card — the unified MCP card standard cell";
        format = "wannier-cell/1";
        framework = "leptos";
        language = "rust";
        license = "Apache-2.0";
        name = "mcp-card";
        path = "cells/mcp-card";
        revision = "627ec1a44cfef6b9d6a99a1a6e931e5c0e4c4b13";
        source = "estate-authored Owner commission 2026-12-24 (unified MCP card standard)";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "mcp-card-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
