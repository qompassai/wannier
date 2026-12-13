{
  description = "macroquad-game-loop — Rust × macroquad game-loop wannier cell";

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
        description = "macroquad-game-loop — Rust × macroquad game-loop wannier cell";
        format = "wannier-cell/1";
        framework = "macroquad";
        language = "rust";
        license = "Apache-2.0";
        name = "macroquad-game-loop";
        path = "cells/rust/templates/macroquad/game-loop";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "game-loop";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "macroquad-game-loop-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
