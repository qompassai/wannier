{
  description = "unreal-template — folded template cell";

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
        description = "unreal-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "unreal";
        license = "Apache-2.0";
        name = "unreal-template";
        path = "cells/unreal-template";
        revision = "9316fbb0026429d7fd2642d947c6f6fd072eabe1";
        source = "qompassai/unreal-template@9010ea0aa7c8c2c58587a79c651269b71ec1d0db";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "unreal-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
