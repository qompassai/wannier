{
  description = "slint-game-shell — Rust × Slint game-shell wannier cell";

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
        description = "slint-game-shell — Rust × Slint game-shell wannier cell";
        format = "wannier-cell/1";
        framework = "slint";
        language = "rust";
        license = "Apache-2.0";
        name = "slint-game-shell";
        path = "cells/rust/templates/slint/game-shell";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "game-shell";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "slint-game-shell-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
