{
  description = "html — folded language cell";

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
        description = "html — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "html";
        license = "Apache-2.0";
        name = "html";
        path = "cells/html";
        revision = "8e5ba52d2464ae7694bcbcdc95d8f951e2534297";
        source = "qompassai/html@9ec4b6c86ab8fd0c9bad09e8b026bd43e997522b";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "html-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
