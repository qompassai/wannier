{
  description = "vite-template — folded template cell";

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
        description = "vite-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "vite";
        license = "Apache-2.0";
        name = "vite-template";
        path = "cells/vite-template";
        revision = "580d73b91f9d7b8ce9f293a2dd27f7de1710ec4b";
        source = "qompassai/vite-template@fd6543433b3099b175948c528583f0a5ce2dba87";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "vite-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
