{
  description = "qtemplate — folded template cell";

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
        description = "qtemplate — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "qtemplate";
        license = "Apache-2.0";
        name = "qtemplate";
        path = "cells/qtemplate";
        revision = "58fae30c597741522567a5ad502398f6361eac20";
        source = "qompassai/qtemplate@f5950b7978bc1ec30eb8dffff95cf1b3dc2fe59f";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "qtemplate-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
