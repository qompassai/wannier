{
  description = "rtemplate — folded template cell";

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
        description = "rtemplate — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "rtemplate";
        license = "Apache-2.0";
        name = "rtemplate";
        path = "cells/rtemplate";
        revision = "185056f2ac3f3149e2e90637e5e491613ff673d6";
        source = "qompassai/rtemplate@a8be0c6249d060e509006942574a5f5b5e936a64";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "rtemplate-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
