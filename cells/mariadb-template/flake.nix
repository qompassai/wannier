{
  description = "mariadb-template — folded template cell";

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
        description = "mariadb-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "mariadb";
        license = "Apache-2.0";
        name = "mariadb-template";
        path = "cells/mariadb-template";
        revision = "b0cd0de3109fe19d8845859d11d0ebbf7932483b";
        source = "qompassai/mariadb-template@58e327313c8eb6581f9e0905635c11ee7036a932";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "mariadb-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
