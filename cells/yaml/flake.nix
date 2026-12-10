{
  description = "yaml — folded language cell";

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
        description = "yaml — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "yaml";
        license = "Apache-2.0";
        name = "yaml";
        path = "cells/yaml";
        revision = "a0f6830f0a35d72b168ed4703e8bf544e8bd9150";
        source = "qompassai/yaml@2692b8a2094ddd28fd3a8e5c65983772aa4de17e";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "yaml-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
