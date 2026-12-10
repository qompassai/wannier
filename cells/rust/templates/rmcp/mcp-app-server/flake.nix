{
  description = "mcp-app-server — Rust × rmcp framework template (MCP Apps)";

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
        description = "mcp-app-server — Rust × rmcp framework template (MCP Apps)";
        format = "wannier-cell/1";
        framework = "rmcp";
        language = "rust";
        license = "Apache-2.0";
        name = "mcp-app-server";
        path = "cells/rust/templates/rmcp/mcp-app-server";
        revision = "0cf9657bd7a469df2037be60f92952973b114ec8";
        source = "estate-authored";
        useCase = "mcp-app-server";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "mcp-app-server-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
