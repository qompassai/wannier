{
  description = "ztemplate — folded template cell";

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
        description = "ztemplate — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "ztemplate";
        license = "Apache-2.0";
        name = "ztemplate";
        path = "cells/ztemplate";
        revision = "d4382464aae6fc67f2ac62e48cf6a75bbcdd8d82";
        source = "qompassai/ztemplate@932d5786973568dc0373ff001689e8a75fa1b7d3";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "ztemplate-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
