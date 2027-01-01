{
  description = "vrm-census — folded tool cell";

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
        description = "vrm-census — folded tool cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "vrm-census";
        license = "Apache-2.0";
        name = "vrm-census";
        path = "cells/vrm-census";
        revision = "324c5b0746e330191f65ee981747573fc91e1c5e";
        source = "estate-study game-character-re-studies-20261204/vesper-isles/tools/vrm_census.py@sha256:bc9d83c64b2f819c79a806e0734cc2c3220bc9b0aa8c919791dd61cfe582d5d9";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "vrm-census-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
