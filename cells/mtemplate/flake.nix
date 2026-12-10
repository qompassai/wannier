{
  description = "mtemplate — folded template cell";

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
        description = "mtemplate — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "mtemplate";
        license = "Apache-2.0";
        name = "mtemplate";
        path = "cells/mtemplate";
        revision = "68d2ce9234cd660b29aca1883be3466d7321c568";
        source = "qompassai/mtemplate@f7b07e74e0392e1fb8357358c92bb6913ebad0f3";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "mtemplate-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
