{
  description = "mesa-template — folded template cell";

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
        description = "mesa-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "mesa";
        license = "Apache-2.0";
        name = "mesa-template";
        path = "cells/mesa-template";
        revision = "c9e22c6a9a7793406f58a8e7e2e835bc7a8e3b94";
        source = "qompassai/mesa-template@99c2c7146b6efa14374aba016d9dab811f95af51";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "mesa-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
