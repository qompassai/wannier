{
  description = "neomutt-template — folded template cell";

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
        description = "neomutt-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "neomutt";
        license = "Apache-2.0";
        name = "neomutt-template";
        path = "cells/neomutt-template";
        revision = "bfceb06bace37195093509a11af0651a6d9fc341";
        source = "qompassai/neomutt-template@8200ef6d1a140728da03136e2de6643287b51714";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "neomutt-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
