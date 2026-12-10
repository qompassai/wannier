{
  description = "css — folded language cell";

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
        description = "css — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "css";
        license = "Apache-2.0";
        name = "css";
        path = "cells/css";
        revision = "5d13ad276a010e34b6ef55be2b5d421845770ad5";
        source = "qompassai/css@8c0120db3600caacadd4f51fbeb51189176f1e89";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "css-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
