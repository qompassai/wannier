{
  description = "android-template — folded template cell";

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
        description = "android-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "android";
        license = "Apache-2.0";
        name = "android-template";
        path = "cells/android-template";
        revision = "0a6903ce2e560e7fb4cef1c2cf8ab2430559c3cc";
        source = "qompassai/android-template@c3a4c7821c0c14c0bb1f4ff03cfdc3ad290b8d44";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "android-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
