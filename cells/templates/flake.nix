{
  description = "templates — folded template cell";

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
        description = "templates — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "templates";
        license = "Apache-2.0";
        name = "templates";
        path = "cells/templates";
        revision = "053963458f7a4363693fc609563919c346eec083";
        source = "qompassai/templates@6022968f1bc2d7d0eb9e01f333f74e66b180abe7";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "templates-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
