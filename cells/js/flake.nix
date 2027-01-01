{
  description = "js — folded language cell";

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
        description = "js — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "js";
        license = "Apache-2.0";
        name = "js";
        path = "cells/js";
        revision = "72e6590bd7d86508d1c1bfc6f080582b05c3048b";
        source = "qompassai/js@8dc03c21a1956c58520aff833b89a5506262a80d";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "js-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
