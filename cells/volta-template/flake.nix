{
  description = "volta-template — folded template cell";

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
        description = "volta-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "volta";
        license = "Apache-2.0";
        name = "volta-template";
        path = "cells/volta-template";
        revision = "50f6b99e7d94b2b48b0f4d6441d914536a02604f";
        source = "qompassai/volta-template@b93b1a8dfc57564a25b1c0ab4e38b7a5a31e07f9";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "volta-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
