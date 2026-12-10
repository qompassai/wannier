{
  description = "qgo — folded language cell";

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
        description = "qgo — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "qgo";
        license = "Apache-2.0";
        name = "qgo";
        path = "cells/qgo";
        revision = "a9c29b18c0f2f4823da191d061b73699cce0e8e8";
        source = "qompassai/qgo@079f977172ecf8be20daad88245308c0174a6534";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "qgo-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
