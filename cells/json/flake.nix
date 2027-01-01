{
  description = "json — folded language cell";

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
        description = "json — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "json";
        license = "Apache-2.0";
        name = "json";
        path = "cells/json";
        revision = "c14418a82fe3e226e8d4b06542027fedbc83f0e9";
        source = "qompassai/json@ee9491c8098e371d6dde9d42541389fb53964e87";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "json-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
