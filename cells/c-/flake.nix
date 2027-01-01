{
  description = "c- — folded language cell";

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
        description = "c- — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "c-";
        license = "Apache-2.0";
        name = "c-";
        path = "cells/c-";
        revision = "7f91340da75c1dca2d25e6c4fb79036c4ddb535b";
        source = "qompassai/c-@1bc512d8ed39c28d237761358be3793f36b48478";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "c--template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
