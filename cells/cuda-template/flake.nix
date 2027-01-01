{
  description = "cuda-template — folded template cell";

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
        description = "cuda-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "cuda";
        license = "Apache-2.0";
        name = "cuda-template";
        path = "cells/cuda-template";
        revision = "886f0531089d00a690636f59fdbf497c4b5b5497";
        source = "qompassai/cuda-template@fa9d7893058fe132c32738420dd362d001375874";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "cuda-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
