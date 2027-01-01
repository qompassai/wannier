{
  description = "angle-template — folded template cell";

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
        description = "angle-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "angle";
        license = "Apache-2.0";
        name = "angle-template";
        path = "cells/angle-template";
        revision = "9fa0e69f9b4eef1abdb5ec05e614c76eb0b1968f";
        source = "qompassai/angle-template@0bbfb417bc063259ffdb5801721432631849dfc0";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "angle-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
