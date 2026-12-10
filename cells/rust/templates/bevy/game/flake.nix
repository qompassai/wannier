{
  description = "game — Rust × Bevy framework template";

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
        description = "game — Rust × Bevy framework template";
        format = "wannier-cell/1";
        framework = "bevy";
        language = "rust";
        license = "Apache-2.0";
        name = "game";
        path = "cells/rust/templates/bevy/game";
        revision = "8ae9a4f8f1914961b043b013bdc8fdfc4b188bd4";
        source = "estate-authored";
        useCase = "game";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "game-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
