{
  description = "c — folded language cell";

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
        description = "c — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "c";
        license = "Apache-2.0";
        name = "c";
        path = "cells/c";
        revision = "f3960ecf63d32b0516c6d696ccf28f788cb9c52c";
        source = "qompassai/c@76497be2c0b23ee8c5c9dccaeed062b961c97793";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "c-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
