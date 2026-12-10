{
  description = "nginx-template — folded template cell";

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
        description = "nginx-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "nginx";
        license = "Apache-2.0";
        name = "nginx-template";
        path = "cells/nginx-template";
        revision = "b9f56f76a4cd2021206f7153cf1c9beecde04d57";
        source = "qompassai/nginx-template@ae82a8282863c413eb03227ead2c49a97ec5ff9e";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "nginx-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
