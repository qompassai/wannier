{
  description = "Shell — folded language cell";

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
        description = "Shell — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "shell";
        license = "Apache-2.0";
        name = "shell";
        path = "cells/shell";
        revision = "268f711a117e3b9ecb56e0aed08a11e663f9d3a2";
        source = "qompassai/Shell@a674648d10ed591919f36988ca8345c32d082ae5";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "shell-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
