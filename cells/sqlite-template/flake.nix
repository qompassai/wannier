{
  description = "sqlite-template — folded template cell";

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
        description = "sqlite-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "sqlite";
        license = "Apache-2.0";
        name = "sqlite-template";
        path = "cells/sqlite-template";
        revision = "f9f7f45c37c1de7efd3b8097f271cc68fe08dccb";
        source = "qompassai/sqlite-template@a1c16a30948087317921d7509cc43e8b9590551f";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "sqlite-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
