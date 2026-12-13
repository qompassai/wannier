{
  description = "ratatui-tui-app — Rust × ratatui TUI-app wannier cell";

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
        copyrightHolder = "Nice Thoughts Ranch";
        description = "ratatui-tui-app — Rust × ratatui TUI-app wannier cell";
        format = "wannier-cell/1";
        framework = "ratatui";
        language = "rust";
        license = "Apache-2.0";
        name = "ratatui-tui-app";
        path = "cells/rust/templates/ratatui/tui-app";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "tui-app";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "ratatui-tui-app-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
