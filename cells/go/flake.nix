{
  description = "go — folded language cell";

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
        description = "go — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "go";
        license = "Apache-2.0";
        name = "go";
        path = "cells/go";
        revision = "045e16d5c11dcd759f7f6e2b8aa9aeff38ac3455";
        source = "qompassai/go@0884efe0b766f7ae6bdc77007a31d56173c0791e";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "go-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
