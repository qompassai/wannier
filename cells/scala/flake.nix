{
  description = "scala — folded language cell";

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
        description = "scala — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "scala";
        license = "Apache-2.0";
        name = "scala";
        path = "cells/scala";
        revision = "e826eae31cbf230134ddc189cd60f502570b487b";
        source = "qompassai/scala@0f9af0c9fc9dbbf9c8f772266b53f5d07eee1037";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "scala-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
