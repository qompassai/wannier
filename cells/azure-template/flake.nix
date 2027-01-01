{
  description = "azure-template — folded template cell";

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
        description = "azure-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "azure";
        license = "Apache-2.0";
        name = "azure-template";
        path = "cells/azure-template";
        revision = "4fe7cc540e9989225d8bad65545d6210ff3c9aa9";
        source = "qompassai/azure-template@ef846cb0aaa91900c9010fe580affb78608f9342";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "azure-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
