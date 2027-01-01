{
  description = "mysql-template — folded template cell";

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
        description = "mysql-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "mysql";
        license = "Apache-2.0";
        name = "mysql-template";
        path = "cells/mysql-template";
        revision = "878f0abc9755402bf0710c1669a07dcbff78df2a";
        source = "qompassai/mysql-template@a4d4bd411875e0c0cddc0dd307253836b2c0cceb";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "mysql-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
