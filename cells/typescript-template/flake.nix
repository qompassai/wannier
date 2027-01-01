{
  description = "typescript-template — folded template cell";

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
        description = "typescript-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "typescript";
        license = "Apache-2.0";
        name = "typescript-template";
        path = "cells/typescript-template";
        revision = "7003178f9f89564f92c60ba706f0271ac84cfa41";
        source = "qompassai/typescript-template@757ae0e7b10fa06aa82c547b9817e85059da7ad2";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "typescript-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
