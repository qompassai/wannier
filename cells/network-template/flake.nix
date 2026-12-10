{
  description = "network-template — folded template cell";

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
        description = "network-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "network";
        license = "Apache-2.0";
        name = "network-template";
        path = "cells/network-template";
        revision = "7d182160071f68fc63e2a289019efc4dd2955e62";
        source = "qompassai/network-template@a004534a49a4c6d8880b60beff9ace169b7ed422";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "network-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
