{
  description = "intel — folded template cell";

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
        description = "intel — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "intel";
        license = "Apache-2.0";
        name = "intel";
        path = "cells/intel";
        revision = "4c39688049179898b5c6268addcced81bbb9f2f3";
        source = "qompassai/intel@a359a2866218520f95b77ce640b15d6667912711";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "intel-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
