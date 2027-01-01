{
  description = "gtemplate — folded template cell";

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
        description = "gtemplate — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "gtemplate";
        license = "Apache-2.0";
        name = "gtemplate";
        path = "cells/gtemplate";
        revision = "d561344cec23c25d12fa08aaa9c01668b481c3d6";
        source = "qompassai/gtemplate@0aa01375166f91f431252fee45434515991efa22";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "gtemplate-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
