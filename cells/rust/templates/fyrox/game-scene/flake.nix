{
  description = "fyrox-game-scene — Rust × Fyrox game-scene wannier cell";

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
        description = "fyrox-game-scene — Rust × Fyrox game-scene wannier cell";
        format = "wannier-cell/1";
        framework = "fyrox";
        language = "rust";
        license = "Apache-2.0";
        name = "fyrox-game-scene";
        path = "cells/rust/templates/fyrox/game-scene";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "game-scene";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "fyrox-game-scene-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
