{
  description = "game_templates — folded template cell";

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
        description = "game_templates — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "game_templates";
        license = "Apache-2.0";
        name = "game_templates";
        path = "cells/game_templates";
        revision = "76710c9a2cebdc5b4c544610aed2c32df80895a5";
        source = "NTRanch/game_templates@b40cc1eacddd338a664fd2a872cd41ce42c36227";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "game_templates-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
